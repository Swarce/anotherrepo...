# 30 — The action battle (Build 33)

Read in the 3.12.0 client and the player's files: H = read in the disassembly or measured in the
files, M = inferred. Code: `server/services/src/quests.rs` (`area_list`, `has_action_set`),
`server/services/src/collection.rs` (`action_skill_list`), tools
`tools/content/scan_action_areas.py`, `scan_action_cinematics.py`, `build_action_skills.py`,
`build_skill_table.py`.

## 1. What the Build 32 device test showed

- An action story chapter loaded, but no enemy appeared and the player could not attack. The log
  had no error.

## 2. Enemies (H)

- `GameObjectSpawnManager.SetupSpawnData` 0xDB9CAC walks the area's `waveList`:
  - a row whose `waveNum` differs from the previous one starts a new spawn group (`BaseSpawn`);
  - a row of `type` `RESPAWN` sets the group up as a respawner (`intervalTime` ms, `spawnNum`), and
    one of `type` `TRIGGER` as a trigger zone (`pivot` = the zone, `cutinEvent`, `cameraTarget`);
  - only a row of `type` `NORMAL_SET` creates an enemy (`SpawnData`).
- `SpawnData.Init` 0xCB1E9C finds the row's `pivot` with `GameObject.Find`. Its children are the
  spawn points, and the enemy appears at child number `offset`.
- The area scenes (`area_<id>`) hold a `root` with groups `WAVE_A`, `WAVE_B`, … (1–20 spawn points
  each; 388 of 389 action areas have one), `TRIGGER_<X>` zones, `PlayerStart`, `PlayerResult` and
  camera targets.
- We sent `type` `WAVE_A` and `pivot` "01": no enemy was ever created.
- **Now:** every enemy is a `NORMAL_SET` row on the area's first `WAVE_<X>` group, one spawn point
  each (`server/content/action_areas.json`).
- AI (`WaveInfo.AIId`) indexes aipack's `AIType` list (623 entries): 7 a balanced melee mob with
  frequent attacks, 13 the ranged one, 14 the generic boss (H for the list, the choice is ours).
- Ten late statues have no action-mode action set (`actionset_statue_<psid>`; 128 models have
  one). They are left out of action waves (M: their spawn would have nothing to play).

## 3. Skills (H)

- `CharacterStatus.SetStatueInfo` 0xF17DC4 fills the action skill slots from
  `statueInfo.skillList` by index, through `GameConst.GetSkillTypeFromSkillArray` 0xDB5254
  (table 0x223DC30): 0 attack, 1 skill 1, 2 skill 2, 3 SP 1, 4 SP 2.
- `SetSkillInfo` 0xF18838 skips an entry with an empty name or a level under 1. `SkillInfo`'s
  getters run `SetupFromSkillData` 0xF98D78, which fills name, type, button, cool-down and uses from
  `skill_data_table` by `skillId` (the action battle; the tactical battle uses dtSkillDataTable).
- Which action-set entry a skill id plays (Build 41 pass):
  - `SetSkillInfo` 0xF18838 stores 0 for slot 0, the attack (`cbz w19`), so its `_99` stays the
    combo attack (`DoAttack`).
  - The other slots call `SkillInfo.GetSkillIntId` 0xF992CC, then
    `GameConst.VariationSkillIdToSkillId` 0xDB627C (calls at 0xF18940/0xF18974). That function
    returns ids under 1 and extended ids (`IsExtendSkillId`, 61..70) unchanged; any other id
    becomes NN % 10, with 0 -> 10 (`umull`/`msub`, then `csel`).
  - `FsmEventDoSkill.GetDoSkillEventName` 0xF8370C maps 1..10 through a jump table (`sub 1`,
    `cmp 9`), and extended ids through `GameConst.GetExtendSkillEventName` 0xDB5460. The action
    set hub (`<model>_800_SKILL_HUB`) answers the event with its `SKILL_<entry>` action set.
  - So `SKILL_401_16` plays entry 6 and `SKILL_400_61` plays the extended entry 61.
- We sent `skillList` empty, so nothing could attack.
- **Now:** `battle_statue_info` sends `[attack, skill, {}, SP, finisher]`, with the finisher only
  from rarity 5. §4 says where each id comes from.
- `skill_data_table` rows take those roles (skill type 2; SP and finisher type 3, button 4), with
  the wiki's cool-downs and uses (skill 5 s, SP 3 s with 3 uses, finisher 10 s with 2 uses where
  it gives none).
- **Units and uses (v3 audit, H).** `coolDownTime` is whole seconds: `SetSkillInfo` 0xF18838
  converts `SkillInfo.get_CoolDown` to float seconds with no scale (`scvtf` at 0xF18A08/0xF18A28).
  `limitCount` is checked only for SkillSlotType 4-6 (Special1, Special2, MindSpecial):
  `CanUseSkill` 0xF19914 calls `IsLeftSkillUsableCount` 0xF197A4 only when
  `EnumUtil.IsSpecialSkill` 0xD043A8 (`sub w8,w0,#4; cmp w8,#3`) is true; the timer runs on its
  own. A skill row's uses are never read.
- **Skill Minds (Build 46).** A skill Mind's row (MindSpecial, slot 6) takes the Gamerch Mind list's
  クールタイム (local/wiki-raw/gamerch/minds.json `skill_cooldown`, ☆4 list Wayback 20241110180500)
  through `build_skill_table.py`: SKILL_419_08 『シアーハートアタック』 10 → 20, SKILL_101_10 10 → 20,
  19 rows in all. A statue page's printed cool-down still wins; uses (2) and rates (100/150) stay
  jdr-default.

## 4. Which skill fills each slot (wiki H, policy M)

`tools/content/build_action_skills.py` writes `server/content/action_skills.json` (Build 41):

- **Wiki (113 statues, 48 with a finisher).** The skill, SP and finisher names on the Gamerch
  statue pages (research b33, plus five SP2 blocks read again in b34), matched to the game's
  `SKILL_NAME_<p>_<NN>` labels, per slot:
  - strict: equal after a wide normalisation (NFKC; brackets, dots, dash variants, tildes, `!`/`?`
    and one trailing ッ dropped; `［＋］` kept, since 304_14 and 304_18 differ only by it);
  - several labels with the same text: a finisher takes the one at the retail cinematic entry
    (§5). This fixes 3040_03/3040_13, which got `SKILL_304_03` (no cinematic) instead of `304_08`.
    A skill or SP keeps the first label (the 4011, 3001, 4040, 4190, 3050 and 3321 groups are
    unresolved);
  - fuzzy: a difflib ratio of at least 0.80 with the runner-up under 0.60 (wiki typos and
    kana/kanji variants; 25 slots);
  - an SP2 block with a blank name (3330_03) takes the single label of the statue's NN decade at
    the cinematic entry.

  A statue with any matched slot counts as wiki-sourced; each slot's match method is in its note.
- **Otherwise (jdr-default, 179 statues).** The statue's tactical skills: the normal one as the
  skill and the special one as the SP skill. A skill that would play the cinematic entry, or has
  no action-set entry (5290_04), is skipped. From rarity 5 the finisher is the single label at the
  cinematic entry (57 statues). None is set when several labels sit there (28 statues held, e.g.
  3041 304_06/304_16, 4011 401_06/16/26), and none for 4000_18, whose ★6 page has no SP2 block.
- The wiki supports this policy: across the Gamerch statues the cinematic never sits in the skill
  or SP slot, and every wiki finisher but 3090_03 is the cinematic (3090 has no cinematic set).
  Whether 6★ awakenings had a cinematic finisher in the action era is unknown (M).

## 4a. Build 43 kits (research-b43/action_skills; wiki H/M, policy M)

`build_action_skills.py --research-kit local/wiki-raw/research-b43/action_skills/results.jsonl`
(189 verified records for 72 jdr-default statues, read live 2026-11-22):

- **47 statues get a wiki kit** (34 from Gamerch names, 13 from ShoutWiki only). Gamerch names
  (older DB template, no cool-downs) match as in §4. ShoutWiki's English fan names are not matched
  (only our own translations could bridge them); its cool-downs and uses are kept as printed, on
  the matched id or on the jdr-default pick (17 slots). 9 printed values have no slot id to carry
  them (the SP of 1000_04, 1130_04, 2000_04, 2010_04 and 3330_04; 2081_14, 2111_03 and 4190_14
  finishers; 4190_14's skill) and are dropped. Unusual numbers kept as printed: 5050_04 SP 3 uses /
  16 s and finisher 2 / 6 s, 2000_04 finisher 3 uses.
- **Slots the wikis leave out keep the jdr-default pick** (marked `"from": "jdr-default"`), so no
  statue loses a finisher; a default pick a wiki slot already holds is dropped. The b33 statues
  keep §4's rule (none).
- **Shared names:** when several labels carry a skill's or SP's name, the one the action set plays
  off the cinematic entry wins (3322_08 SP 肉の芽 → 332_63, the 3322 set has no entry 2; 4043_08
  skill → 404_31), else the one extended label (3020_28 SP → 302_61: the researchers note that the
  event ★6 statues' SP is their `_61`/`_63` label).
- **Held finishers:** 10 of the 28 resolved by the research verdicts (`finisher_label`, the wiki's
  finisher name = one candidate label's text; checked to be at the cinematic entry): 2081_13
  208_16, 4040_13 and 4042_03 404_09 (Gamerch names, agreeing), 3000_13 300_08, 3001_04 300_16,
  3040_04 304_08, 3041_04 304_16, 4192_04 and 4194_08 419_26, 4193_08 419_10. 18 stay held.
- **Not usable in the action battle** (ShoutWiki "Not Usable in Old Mode", high): 3323_08, 4031_18,
  5010_04, 5010_14, 5030_04, 5080_04, 5100_14, 5150_04, 5290_04, 5320_04 carry
  `"actionMode": {"usable": false, ...}` with the page. Their kits stay; the server does not act on
  the flag yet.
- `assist_skill` records are not read: the action battle gets no assist skill (assistSkillInfo
  `{}`, §7). The five Gamerch assist names equal the ids already in the skill slot (103_09, 201_19,
  204_09, 329_09, 412_09).
- `build_skill_table.py`: a `"from": "jdr-default"` slot takes a role only after the wiki-matched
  slots, and within each group a slot with a printed cool-down comes first (40 rows change).

Build 44 (`--research-kit` once per research-b44 family file; of topic action_skills only the
Action Battle flags are read, the tactical cool-downs go to `dt_cool_turns.json`, doc 26 §4):

- **1090_13** (★5 Solitary Straizo): the official press release (Bandai Namco via 4Gamer,
  2018-08-10; the names high) gives its skill 回し蹴り (109_01) and SP このストレイツォ容赦せん！.
  That SP text is both 109_04 and 109_07; the action set has no entry 7, so §4's rule takes
  109_04. research-b43/action_skills had filed the Gamerch ★5 華麗なる跳躍 page under 1090_03;
  research-b43/statues showed the page is 1090_13's, so `REFILE` moves those records (the finisher
  109_06 now cites that page as `also`) and 1090_03 returns to the jdr-default kit.
- **Not usable in the action battle** (in-game profiles ending with the Tactical-Battle-only tag,
  read on an ameblo player blog, high; the client's own PROF_TEXT strings agree): 5170_14 and
  5220_14 get `actionMode`. 5010_04's profile has no tag, against ShoutWiki: kept as
  `actionMode.sourceSays` (medium), not applied.
- No action-era kit is new: the Reddit kits are tactical (2019-10), and no b44 source gives the
  remaining ~104 kits or the 18 held finishers.

v3 audit (2026-12-01; `--research-kit local/wiki-raw/research-v3/action_skills/results.jsonl`, one
record): **4190_13** (★5 Solitary Kira) had no skill (the Gamerch page lists only the SP and
finisher), so `skillList[1]` was `{}` and it had no Skill button. The publisher announcement
(v3_kira_release, gamer.ne.jp, 2017-06-01, high) names its skill 『キラークイーンッ』！！: a strict
match to `SKILL_NAME_419_05`, whose `SKILL_TEXT_419_05` gives the same mark-and-detonate mechanic
(419_35 has the same text but sits in the 31–40 Kawajiri block; §4's rule takes 419_05). The slot
carries `"from": "v3_kira_release"` and the announcement is listed as `also`; the cool-down and uses
stay skill_data_table's jdr-default 5 / 0 (no source prints them). The announcement also confirms
the SP name 野郎ォ―――ッ！！ (419_09); the finisher name has only the Gamerch source.

## 5. The SP cinematic (H)

- The statue's own action set starts it: its `SKILL_<entry>` FSM runs `DoChangeBattleSceneMode`
  (or the `CameraKeep` variant) with `mode` 2. The chain is:
  - `DoChangeBattleSceneMode.OnEnter` 0xCFF29C;
  - `ChangeModeActionBattle` 0xCFF374;
  - `BattleManager.ChangeMode` 0xC072B8;
  - `StartSpecialSkill` 0xC07694;
  - `SpecialSkillSceneControl`;
  - back to battle with `ReturnToBattleMode` 0xCB2FD4.
- `GetCameraAnimatorController` 0xCB3040 builds the camera's bundle and asset path from
  `CharacterObject.PersonalId` and `spSkillVariation`, then calls `ResourceManager.GetResources`.
  The bundles are `animation_statue_spskill` (83 in the player's files).
- No server data picks the camera, the scene or the clips.
- `server/content/action_cinematics.json` (`tools/content/scan_action_cinematics.py`) lists, per
  model id, the cinematic entries and every `SKILL_<NN>` entry of its action set. Entry numbers
  only.
  - 70 of 128 action sets have a cinematic entry. It is entry 6, 8, 9 or 10; 3321 has two (6 and 8).
  - 13 model ids have an spskill bundle but no mode-2 set: the 10 statue models without an action
    set (3323, 4031, 5001, 5030, 5080, 5100, 5150, 5170, 5220, 5320), 5140 (its action set has no
    FSM), and 5070 and 5110 (no action set, no statue in our roster).
- `statue_special_scene_data_table` stays empty (a test checks it). Its `Data` holds:
  - `statueId`;
  - `specialRetireData` / `dtSpecialRetireData`: a condition, two params and long/short
    `ExcelCameraId`;
  - `spcialSkillSceneData`: `spSkillVariation`, `spSkillSceneParam1`, `spSkillSceneParam2`.

  `IsEnableSpecialSkillSceneData` 0xCB4024 needs both params non-null, and `CreateActorObject`
  0xCB3624 calls `Substring` on them, so a short or blank param would throw. No retail rows exist
  for either part.
- Tests (`collection.rs`):
  - no served skill or SP id plays a cinematic entry;
  - every jdr-default finisher plays one;
  - wiki finishers are not required to (3090_03).

## 6. Open (M)

- The callable support and Mind Links in action battles (JoJo Links: §7, Build 41). Star
  missions are served since Build 42 (7/8/20, docs/research/11 §4); not yet seen on a device.
- Waves beyond the first group of each area; respawning and trigger groups.
- Action drops: `WaveInfo.dropList` is `[]`, so the HUD chest counter stays at ×0 (2017 footage
  shows ×1). The counter reads `BattleManager.get_getDropItemInfo` 0xC00C78, filled only by
  `AddDropItem` 0xBFED60 from `BaseSpawn.BattleEventCallback` (per-spawn drop on death). No source
  gives the drop contents (v3 audit, held).
- Graphics slider: `effectReductionParam` is empty, so no effect is reduced at any level
  (`EffectManager.checkReduction` 0x1039200; docs/research/12 §1, held).
- Policy, optional: the server does not yet refuse a team whose statue has `actionMode.usable`
  false in an action stage (§4a).
- Script cameras: since Build 42 every id the action sets request has a set (62 were missing and
  left the camera frozen; docs/research/31 §10). Our shots stay near the follow camera; the
  client's own shots for these ids are unknown.

## 7. Leader and assist abilities, statue traits, JoJo Links (Build 41)

Read in the 3.12.0 client (H unless marked). Code: `collection.rs` (`action_leader_ability`,
`tribe_type_list`, `assist_ability_list`, `ACTION_AFFECT`, `jojo_link_list`), tools
`tools/content/action_vocab.py` (the shared parser), `build_action_abilities.py`,
`build_assist_abilities.py`, `build_statue_traits.py`, `build_jojo_links.py`.

- **AbilityInfo.** The action battle needs `isInit` true and the params inline:
  `{abilityId, abilityLevel, abilityName, abilityParamList [{affectId, giveLimit,
  paramListLv1_0..7, paramListLv10_0..7}], isInit}`. With `isInit` false it looks in the action
  AbilityDataTable, which we do not ship. `IsValid` 0x205EBFC needs an id, a param list and one
  affectId. AddAffect 0x2062884 clamps the level to 1..10; every slot is
  `RoundToInt(Lerp(Lv1, Lv10, (L-1)/9))` (GetAffectParamValue 0x205F328). From an affect_table
  row only `affectId`, `prvs` and `baseAffect` are read; an unknown id is dropped silently.
  `giveLimit` 0 is never active, -1 never runs out.
- **Units** (UpdateActiveAffectParameter 0x2066F84, jump table 0x236a85c). Every `*_CON` /
  `*_RATECON` is `fixed + RoundToInt(permil × 0.001 × base)`. p1 = target tribe (`ATRBT`) or
  StatueType (`STYPE`); p2 = seconds × 10 (DEFEAT, ASSIST_USE), the HP threshold per mille
  (OVER/UNDER_HP) or the holder tribe (ATRBT). The bases with a consumer: 1–20, 23–26, 27,
  45–57, 60, 61, 74–79, 81, 88–91. CONVERT 68–73 and gold / EXP 29–33 take the default case (no
  effect). **HP1 58 and BARRIER 59 are consumed outside that switch** (correction, v3 audit
  2026-12-01; an earlier note listed BARRIER as having no consumer):
  - BARRIER: `AttackReceiver.CreateAttackReceiveInfo` 0xC9D4DC calls `HasBaseAffect(0x3b)` at
    0xc9d8f0; with damage ≥ 0 it calls `ReduceBaseAffectUsableCount(0x3b, false, 1)` at 0xc9d950
    and zeroes the damage (0xc9d954). A flag in w27 (0xc9d8a8, not traced) skips the block.
  - HP1: `CharacterStatus.DealHpDamage` 0xF0F744: on HP ≤ 0, `HasBaseAffect(0x3a)` 0xf0f7c4,
    `ReduceBaseAffectUsableCount(0x3a)` 0xf0f804, then HP = Max(1, hp) 0xf0f814.
  - The charge count is the param's `giveLimit`: `ApplyAbilityAffect` 0xF17470 passes it as
    AddAffect's usableCount (0xf177b8 → 0xf17810). Neither path reads a param, so the slots are 0
    (M). `action_vocab.py` maps 「N回だけ、ダメージを受けなくなる」 to `AF_BARRIER` and
    「…1度だけHP1でくいしばる」 to `AF_HP1` (unit `limit`: giveLimit N).

  | Wiki | p0 |
  |---|---|
  | `N%` | N × 10 (taken damage and "-" lines negative) |
  | `xX` | round((X − 1) × 1000) |
  | flat `+N` | the `*_CON` base, N |
  | SP uses +N | `BASE_SPSTC_ADD` (27, CalcAdditionalSpSkillUsableCount 0xF18E3C), N |
  | `X% of HP/DEF → ATK` etc. | `*_BOOST_*` (74–79, CalcParamBoostValue 0x206A22C), N × 10 |

- **Conditions** (UpdateAffectCondition, jump table 0x236a808): ORAORA = DoDoDo mode, DYING
  = HP ≤ 30%, ALONE, HALF ≤ 50%, FULL ≥ 100%, DEFEAT and ASSIST_USE stack, ATRBT = the holder's
  tribe flag has bit p2, OVER/UNDER_HP = rate ≥ / ≤ p2/1000.
- **Stacking.** AmplifyAffect 0x2066150 adds a timer of p2 × 0.1 s up to 15 stacks; the effect
  applies once per stack. Kills feed DEFEAT on the killer. ASSIST_USE is fed only by event 18
  (ChangeAssistTeamUnit) of the action assist character, which we do not send (assistSkillInfo
  `{}`): those lines show on the cards but do nothing yet (M on who raises the event).
- **Order** (CharacterStatus.SetStatueInfo 0xF17DC4): tribe flag and base stats, statue
  abilities, Minds, JoJo links (4), leader (6), support (7), Mind links, assist abilities (11),
  tarot, then max HP. So HP lines count at battle start only, and an HP-type base may only use
  PRVS_NONE or PRVS_ATRBT; ATK and DEF are live.
- **JoJo Links.** `teamInfo.jojoLinkList` (+0x28) goes to all three members:
  ApplyJojoLinkAbilityAffect 0xF17A30 applies each entry whose abilityInfo is valid (source 4,
  key charaLinkId, so the ids must be unique). type, dataList, name and matchType are never read,
  and the client checks no members: the server decides (doc 26 §1).
- **Level (Build 42).** `abilityLevel` is 1 plus the statue's opened leader squares (tree effect
  11, +3 each, three squares: Lv10 with all), on both `leaderAbilityInfo` and
  `dtLeaderAbilityInfo`. The tree screen shows `leaderAbilityInfo.abilityLevel` as the current
  level. Supporters stay at 1.
- **Sources.** BattleSceneUtil.CreateTeam 0xC11564 applies the leader seat statue's
  `leaderAbilityInfo` to all three members; a supporter's when `followStatus` is 3 (we send 3).
  Assist abilities: per seat statue, found by id in that assist's `assistAbilityList`
  (GetAssistAbilityIndex 0xD316C8), so the ids stay those of `dtAssistAbilityList`.
- **Crit.** probability = max(5 + dealer delta + receiver delta, 0), banker's rounding: x1.10
  adds nothing alone, x1.20 adds 1%.
- **tribeTypeList.** `[{tribeTypeId}]` is OR'd into the attribute flag (AffectStatus.SetStatueInfo
  0x2062124): the ATRBT conditions and targets, the detail screens' trait list and the tactical
  Vampire death effect read it. The tactical battle ignores `leaderAbilityInfo` and
  `assistAbilityList`.

What we send:
- **Leader** (`server/content/action_abilities.json`): 142 statues from the wiki leader numbers
  (136 Wayback dump, 6 live Gamerch pages), 328 lines, 131 statues with every line served. Lv10 =
  the wiki MAX when plausible (220 lines), else Lv1; a bare `(v)` after the value is read as the
  MAX (3 lines, M). `ACTION_LEADER_LEVEL` = 1 (the wiki's Lv1 values; raising it is an owner
  decision). Held: gold/EXP (1010_01/02/03, 4110_01/02/13), DoDoDo-mode DoDoDo charge (2111_03, no label), PER_STYPE (3000_13, not traced), 4150_03
  "ATK+37.8" (not an integer). 4110_01 sends `{}`. Build 43: 144 statues, 333 lines (133 with
  every line served): 3041_03 and 4000_23 leave `RESEARCH_HELD` (research-b43/assists re-read their
  live pages; the higher-confidence record wins), and their Gamerch traits now count for
  `statue_traits.json` too (same sets as ShoutWiki's). v3 audit (2026-12-01): BARRIER is served
  (`AF_BARRIER`, giveLimit 1) for 4190_13, 3321_03 and 3100_12 (their lines read 「1回だけ」 /
  「一回だけ」), so 336 lines, 136 statues with every line served. Open: the leader goes to all three
  members (each gets one charge; whether the original was per member is unknown) and the order
  when several hits land in one frame.
- **Statue ability** (`abilityList`, `action_abilities.json` "statues", v3 audit 2026-12-01):
  `CharacterStatus.SetStatueInfo` 0xF17DC4 calls `ApplyStatueAbilityAffect` 0xF17370 (call at
  0xf17f84), which applies every valid `BaseStatueInfo.abilityList` entry (+0xb8) with source 2,
  the same inline form as the leader. `statue_info` sends `[{abilityId STAT_<sid>, abilityLevel 1,
  abilityName ABI_STAT_NAME_<sid>, abilityParamList, isInit true}]` for a statue with a row, else
  `[]`. Only rows from `--statue-research` files are built: 4190_13 平穏への渇望 from the
  publisher announcement (v3_kira_release, gamer.ne.jp 2017-06-01; the Gamerch live page agrees,
  medium): `AF_HP1` giveLimit 1, `AF_ALONE_SP_SKILL_RATEADD` 200, `AF_COMBO_GAUGE_RATE` 1000
  (Lv1 = Lv10, no MAX printed). The streak formula stays client-side and unknown. The other
  statues' Gamerch `statue_ability` records (research-b33) are not built yet.
- **Assist** (`assist_abilities.json` "action", 104 statues; Build 43: 105 with 3180_62): the cited record's lines (JP via
  the parser, ShoutWiki `{stat, value}` through an English table), else the inline tactical row;
  `DTAF_DMG_RATEADD` and the other tactical-only affects become their `AF_*` twins. The card name
  follows the first line's kind (`ABI_AST_<KIND><tier>_N`), so a move-speed card no longer says
  "ATK Assist". Held lines: KO timer, collision and explosion damage, invulnerability,
  always-crit, status procs, two conditions, extra text.
- **Traits** (`statue_traits.json`): 261 of 292 statues (134 live Gamerch pages, 61 ShoutWiki
  categories, 66 family fill); 31 statues in 17 families have none. Gamerch wins the 6
  disagreements (ShoutWiki misses a category). Assist-only Gamerch records have no leader record
  to match by, so they are not used. Build 43 (research-b43/links_traits_minds, all medium): 270
  statues. 3040_13, 3001_13, 3330_02 and 2000_12 take their siblings' Gamerch sets (the family
  fill had dropped them because ShoutWiki ★4 pages miss categories), 4090_71/73 Stand User (the
  only Tonio page with a 特徴 row) and 4090_72 by family fill, 5000_03/04 Stand User as a lower
  bound. 13 statues (Speedwagon, Stroheim, Suzi Q, Erina, Reimi) are sourced as no tribe
  (`noTribe`, still `[]`). An empty Gamerch 特徴 row is never read as "no tribe" (3040_13's page
  has one). Still none: 4280_72 and the Part 5 tactical-only statues 5000_22/23/24/62, 5140_04,
  5170_14, 5220_14, 5330_72.
  Build 44 (research-b44, rule 6 of the builder; docs/CONTENT.md "Research collections"): 277
  statues. In-game status tabs on an ameblo blog (high) give 5220_14 [5, 10], 5010_04 [5, 9] and
  3330_04 [1, 5]; the atwiki statue page (archived RSS, high) gives 5170_14 [5]; a Reddit
  translator's guide (medium) gives Team Bucciarati (9) to 5000_04/24, 5010_14, 5030_04, 5050_04,
  5080_04 and 5100_14 and Hitman Team (10) to 5140_04 and 5150_04. ShoutWiki categories miss these
  team traits (added in 3.9.0, 2019-06, after many pages were written), so a set that strictly
  contains ours replaces it; a smaller or different one would only be reported. The family fill
  then gives 5050_03, 5000_03, 5000_22, 5000_23 and 5000_62 [5, 9]. Only 4280_72 and 5330_72 have
  no source. Trish's 性別(女) (17) stays unsent, so link 054 stays held. These change which teams
  meet the trait links (Stand User ×3 now counts 3330_04 and 5170_14).
- **JoJo Links** (`jojo_links.json`, doc 26 §1): 53 links served (48 by members, 5 by trait:
  11, 12, 13, 14, 33), 25 held; Lv1 = Lv10, sent at level 1. Build 43: 56 served, 22 held (doc 26
  §1).
  New rows `AF_SPSTC_ADD` (SP uses +1) and `AF_FNT_VCT_CRT_DMG_RATESUB` (near-death crit damage
  taken).
- Not verified on a device: inline `isInit` cards, the leader window, the trait screens, the link
  window.

## 8. DoDoDo (Build 46)

- **Stock (H mechanism).** BattleSceneUtil.SetupOraoraGauge 0xC13130 (from BizarreQuest and
  VSData InitSetup) sums `StatueInfo.oraGauge` (+0x54) over the team into
  `OraoraGaugeCountMax`. The gauge holds 3000 points per stock (OraoraModeManager cctor
  0xC42674), the mode can start at one full stock (get_ModeReadyForBegin 0xC40E48) and burns
  2000 points a second (CheckOraoraModeEnd 0xC420B0). Until Build 46 we sent `oraGauge` 0, so the
  maximum was 0 and DoDoDo could never start.
- **Values (medium-high).** `collection.rs::ora_gauge` sends ★3 1, ★4 2, ★6 3: the Lv1
  ドドドストック of action-era status screens (local/wiki-raw/research-b33/camera-pack/review:
  aiwo3bpuJj8.md l.204-212, XdsYYHonCbc.md l.176-182 team sum 3 = ★4 2 + ★3 1, 9ENmP-nor4Q.md,
  mRvY0MOZ1JM.md l.437). ★5 has no Lv1 read; the only one is 3 on ★5+1 Josuke at Lv65
  (pKz0uNxNKC4.md), so ★5 sends 3 (jdr-default); ★1 and ★2 (none in the catalogue) send 1
  (jdr-default). Never 0. Growth-tree stock squares are not built (no sourced values).
- **Per-type effects (H).** The effect bits come from the client constant
  EnumUtil.GetOraoraAffectType 0xD129C8 (table 0x223DC60, called from
  CharacterObject.BattleEventCallback 0xF0B89C): Brave/Courage 99 (speed, damage taken down,
  armour), Intelli/Tactical 12 (Skill/SP cool-downs charged, no SP cost), Tenacity/Fighting
  Spirit 17 (speed, damage dealt up), Unity 128, Maverick 259. This matches the pack's Action
  1.0.0 description (v3_appliv). `oraoramode_setting.statueModeInfoList[].affect` is unread
  (GetOraoraAffect 0xC42B88 has no callers), so the audit's proposed 97/12/17 there would change
  nothing and is not sent. Magnitudes are the GameConst fallbacks already served (docs/research/12
  §1).
- **Held.** `teamUniteInfo` (BattleModeSetting +0x20) and `teamSacrificeInfo` (+0x28: braveAddDEFRate
  0x10 ... hpReduceRate 0x2C, read by AffectStatus.UpdateOraoraAffect 0x2068304) are zero-filled:
  Unity and Solitary DoDoDo give no team boost and drain no HP until footage or an owner decision
  gives the rates.
- Not verified on a device: the stock display (1/2/3, summed over the team), the gauge filling
  and the per-type effects.

## 9. Build 46: v3 research-pack audit fixes (summary)

The owner's research pack v3 (2026-11-15) was checked against the server row by row; each fix
cites its source in the content file or doc named. P1-P12 of the fix plan:

- **P1 DoDoDo reachable** (§8): `oraGauge` by rarity (★3 1, ★4 2, ★6 3; ★5 3 and ★1/★2 1 are
  jdr-default). The per-type effects are the client constant; `statueModeInfoList[].affect` stays 0.
- **P2 supporter on the result screen**: `bizarre_end` sends the battle's supporter in
  `supportUserInfo` (docs/research/27).
- **P3 Kira ★5 4190_13**: the empty Skill slot gets 『キラークイーンッ』！！ (§4a, action_skills.json).
- **P4 tactical omens**: bosses and SP-capable mobs get charging AI tables (docs/research/11 §3;
  the table split is jdr-default).
- **P5 statue abilities and the Kira barrier** (§7): `StatueInfo.abilityList` is served, and the
  BARRIER (59) and HP1 (58) charges go to giveLimit.
- **P6 [連] time stop**: SKILL_532_01 sends `skillWait` 0 (docs/research/11 §5).
- **P7 first-clear and special rewards**: credited and reported once (docs/research/10 §3.9).
- **P9 Mind 2017** (docs/research/16): the only Mind with an action `abilityInfo`:
  受けるダメージ+500.0% (MAX +300.0%) as `AF_VCT_DAM_RATESUB` +5000/+3000 and the 3回だけ barrier
  as `AF_BARRIER` giveLimit 3. Open: 5× or 6× damage taken.
- **P10 Mind cool-downs** (§3): skill-Mind rows take the Gamerch クールタイム (SKILL_419_08 and
  SKILL_101_10 10 → 20, 19 rows); uses and rates stay jdr-default.
- **P12 docs**: coolDownTime units and the slot 4-6 uses check (§3); held: teamUniteInfo /
  teamSacrificeInfo (§8), action `dropList` (chest counter ×0) and `effectReductionParam` (§6,
  docs/research/12 §1); docs/research/14 Reversal rows corrected (4 turns, ×3, cool turns halved).
  Optional policy, not done: refuse `actionMode.usable` false statues in action stages (§6).

Still open:
- **P8 team intro camera**: an owner decision. The mechanism is read (a `startCamera` in 1-6 or
  11-14 on area 1; `GameConst.GetCameraSetData` 0xDB60C8), but the set choice and every shot value
  are unsourced, so nothing is sent until the owner accepts jdr-default values (docs/research/31).
- **P11 story talk and event ids**: research first. `startTalkId`, `endTalkId`, `areaEventId` and
  `endEventId` stay empty until a stage-to-script map is derived from the r_ev_* scripts and the id
  format `OnScriptRun` expects is confirmed (docs/research/10).
- Device checks: see the audit's list (DoDoDo stock and effects, supporter portrait, Kira mark and
  detonate, omens, barrier per member or team, time stop, Mind 2017 '+500.0%' text and damage).
