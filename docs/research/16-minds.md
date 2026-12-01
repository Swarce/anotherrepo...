# 16 — Mind equipment (Build 21), abilities (Build 22) and levelling (Build 23)

Read in the 3.12.0 client (H read in code, M inferred).

- **Where Minds live (H).** Equipped Minds belong to a **team seat**:
  `TeamInfo.teamOrder.{leader,memberLeft,memberRight}Statue.equipMindList`, each a full MindInfo
  plus `seq`.
  - `/statue/statue_info` cannot carry them.
  - We store `(seq, mind uid)` per seat, the same for both battle types of a team number, like the
    statue slots.
  - Only filled slots are sent: the client counts the list against the open slots.
- **Slots (H).** There are 8. Seq 1–4 are golden frames (`mindType 1`), 5 the skill frame
  (`skillType 2`), 6 the special-skill frame (`skillType 3`), and 7–8 sub frames.
  - A slot is open when `mindSeqInfo.seqInfoList` (from `team/team_info`) lists it with `openFlg 1`.
  - We opened 1–4 until Build 25; since then 5 and 6 are open too, for skill Minds
    (docs/research/26-links-and-skills.md §3). `/team/unlock_mind_seq` answers with the same info.
- **Capacity (H).** `StatueInfo.mindCapacity` comes from the server; the client never derives it.
  Used CP is the sum of the equipped `cost`s. We send 40 (ours), where it used to be 99. Cost is
  3 × rarity, so three ★4 or four ★3 Minds fit.
  - Build 42: the growth tree's CP squares (effect 10, +4 each, eight per combat statue) raise it
    to max(40, 16 + squares), 48 with all eight (four ★4). The base 16 is design borrowed from
    the Diamond Records PC playtest; the floor keeps every statue at 40 or more. Equips check the
    seat statue's own capacity (51705); a seat whose Minds pass the statue's capacity (the statue
    changed) sends only those that fit, in slot order (`collection::within_capacity`).
- **Equip: `/team/equip_multiple_minds`** `{teamNum, statueSeq, mindList:[{equipSeq, minduId}]}`
  → `{teamInfo}`.
  - The request is the client's diff of changed slots. `minduId 0` clears a slot, and the clears
    come first; "remove all" sends a clear for every filled slot.
  - The server applies the entries in order. A Mind on another seat of the same team moves here,
    which the client asks the player to confirm.
  - Refusals use the client's codes: 51702 no statue, 51709 slot locked, 51103 Mind missing,
    51705 CP over.
  - `/team/equip_mind` (unused in 3.12) shares the same logic.
- **Lock: `/mind/protect`** `{minduId, protectedFlg}` → `{mindInfo}`. The client reads
  `mindInfo.minduId`, so the old `{}` reply crashed. It now stores the flag and returns the full
  MindInfo. `/mind/protect_multi` stores and replies `{}`.
- `mind_list` sets `useFlg 1` for Minds equipped anywhere.
- **Effects (H).** In 3.12 a Mind's `hp`/`atk`/`def` are never read: stats, team power and battle
  use the statue's alone. A Mind acts only through ability and skill infos (`dtAbilityInfo`,
  `dtTokkouInfo`, `dtSkillInfo`, link abilities).
  - Build 21 sent empty `{}` (skipped safely), so equipped Minds did nothing in battle.


## 6. Mind abilities (Build 22)

- **Battle path (H).** For each equipped Mind the client applies `dtAbilityInfo` with the same
  code as the leader ability: it looks the id up in `dtbattle_ability_data_table`, takes the name
  and parameters from the row (`isInit` false), clamps `abilityLevel` to 1–10 and interpolates
  Lv1→Lv10 (per mille). Abilities are always on (`giveLimit -1`). A Mind cap from
  `affect_table`'s limit lists follows; our lists are empty, so no cap.
- **Safe values (H).** An unknown or empty `abilityId` is skipped; `abilityParamList` must be
  `[]`, never null. Inline parameters (`isInit` true) use the names `paramListLv1_0…`, not the
  table's `paramLv1_0…`; we use the table.
- **No numbers survive** for Mind abilities. Only 124 of our 417 Minds have an
  `ABI_MIND_NAME_<id>` label, and the client never shows the name. So the rows are ours
  (`tools/content/build_mind_abilities.py`, jdr-default):
  - 12 shared rows `DT_MIND_<HP|ATK|DEF>_<rarity>`: Lv1 +2/3/5/8 % for rarity 1–4, doubled at
    Lv10.
  - Each Mind gets the stat its wiki stats lean to (`collection::mind_focus`: HP counted at two
    thirds; ATK when the wiki has no stats, which is 263 of 434 Minds in Build 41).
  - `abilityLevel` is the Mind's level (1 until Mind levelling exists).
- **Detail screen (H).** It shows no ability name, only an effect line built from each affect
  row's `affectTextId` with `MindInfo.level`. Until Build 24 our affect rows had
  `affectTextId ""`, so that line was blank; see §8.
- Abilities apply in slots 1–4 (7–8 too, which stay locked offline).

## 7. Mind levelling (Build 23)

- **Routes (H).** `/mind/strengthening {minduIdBase, mindList:[{minduId}], goldRatioInteger,
  goldAddition}` (fodder Minds) and `/mind/strengthening_item {minduIdBase, useItemList:[{itemId,
  count}], …}` (items); both reply `{mindInfo, userInfo, mindList, composeType, itemList}`.
  Build 22 answered them with `{}`, and the result screen crashed reading `mindInfo.maxLevel`.
- **Curve (H).** `mind_level_table` has one row per rarity with the cumulative EXP of levels 1–10;
  the client reads it by position (level L = entry L-1), or the Mind's own `levelUpTable` when
  that is not empty. The cap is `MindInfo.maxLevel` (10).
- **EXP (H).** Items: `exp × count`, ×bonusRate/100 when bonusCondition is 3 (Minds) or 7/8/9 for
  rarity 3/4/5 — the Mind medals give ×1.2. Fodder: `materialExp` (a bonus only for EXP Minds,
  type 3; ours are type 1). Boost items cannot be used on Minds. At most 20 fodder or item kinds;
  protected or equipped Minds cannot be fodder. The client allows one item past the cap, so the
  server clamps.
- **Gold (H).** Fodder: `mindGrowthRare{r}Gold` (100/200/300/400) × target level, with the gold
  ratio; items: `useGold` per item.
- **Server.** Repeats that arithmetic, refuses with the client's codes (51201 protected, 51202
  equipped, 51203 missing, 51205 at the cap, 10102 gold, 10108 items), saves level and EXP on the
  Mind and sends `levelUpTable` and `dtAbilityInfo.abilityLevel` = level. `materialExp` is ours:
  100 × rarity × level. Every Mind stays owned offline, so a Mind used as fodder comes back as a
  fresh level-1 copy.

## 8. Effect lines (Build 24)

The Mind detail screen, the statue detail (leader ability), the formation ability window, the
battle pause screen and the support pick all print ability effects through
`AffectTextUtil.CreateAffectText` (H: callers of 0xDAB998/0xDABD54, among them
`MindInfoUIController.DtUpdateUI` through `UIUtil.SetAbilityText` 0xBA0808,
`StatueInfoUIController.DtUpdateUI`, `FormationUIController.DtUpdateAbilityInfoWindowUI`).

- **Inputs (H, `AddAffectTextParamList` 0xDABA5C).** Each ability parameter becomes one entry
  `{giveLimit, params[8], affectId, affectTextId, condition, baseAffectType, textSortIndex}`. The
  params are the values at the ability level (Lv1→Lv10 lerp); condition, base and text id come
  from the `affect_table` row. A parameter with an empty `affectId` or no `affect_table` row is
  skipped; an empty `affectTextId` is not.
- **Merging (H, `CreateAffectText` 0xDABD54).** The entries are grouped by `affectTextId`. The rule
  of a group is `AffectTextRuleTable.GetRuleParametor(condition, baseAffectType)` of its first
  entry (0xC8FA8C → `GetParametor` 0xC8FC2C, cached under `base × 1000 + condition`):
  - it starts as 8 slots of `Invalid`;
  - if `pvrsRuleList` has a row for the condition, all 8 slots are copied from it;
  - if `baseAffectRuleList` has a row for the base, its non-`Invalid` slots override;
  - a row with fewer than 8 slots throws (IndexOutOfRange); `GameConst.AffectParamCount` = 8
    (cctor 0xDB40F0). The lists are keyed by `pvrs` (+0x10) and `baseAffectType` (+0x14); the
    first row of a key wins (`OnInit` 0xC8F85C).
  - Inside a group, entries whose `Solo` slots hold the same values merge into one line
    (key = the `Solo` values, other slots `INVALID`); `giveLimit`s add up.
  - Per slot, `CombineParam` 0xDAD198: `Combine` (1) adds, `Solo` (2) takes the value, `Invalid`
    (0) gives `GameConst.InvalidAffectParam` = **−1** (cctor 0xDB3264).
  - **No rule does not skip the line (H).** An earlier note said it did. Instead every slot
    shows −1, so `{decimal_Param0}` prints "0.1" and `{mag_Param0}` "0.99". With the empty
    table we sent before Build 24, every effect line would have read that way.
- **Text (H).** Lines are sorted by condition, then `textSortIndex`, and joined with "\r\n". Each
  is `TextManager.GetString(affectTextId)` with the replace tags bound to the merged slots
  (`{Param<i>}` |p|, `{decimal_Param<i>}` |p|/10 as "0.0" 0xDAD7D8, `{mag_Param<i>}`
  ((p+1000)/10)/100 as "0.00" 0xDAD8F4, `{StatueType_Param<i>}`, …). `{BaseAffect}` is
  `GetString("BASE_AFFECT_TEXT_<base>")` and `{Prvs}` is `GetString("PRVS_TEXT_<condition>")`
  (0xDAE01C, 0xDAE174; the number is the enum's int). With a limit mode and a capped Mind
  ability, `AFFECT_UTIL_LIMIT` is appended.
- **Labels (H, read in the player's text.jp).** The client registers each label once across all
  tables, the first row winning (`RegistTextData` 0xB8926C, keyed by the label's hash).
  - `affectText_JP` has `AFFECT_HP_RATEADD_TEXT`, `AFFECT_ATK_RATEADD_TEXT` and
    `AFFECT_DEF_RATEADD_TEXT` = `<STAT>+{decimal_Param0}％`. The earlier note "no label says just
    ATK +x%" was wrong: their text holds no Japanese script (`％` is not in the detector's
    ranges), so they are absent from the translation export, and they need no English.
    `BASE_AFFECT_TEXT_2/4/6` are the same strings.
  - It also has `DTAF_<id>_TEXT` = `{Prvs}{BaseAffect}` for 16 of our 21 ability affect ids,
    the plain HP/ATK/DEF ones among them (our ids follow the client's naming).
    `DTAF_DYING_*` and `DTAF_FULL_HP_*` do not exist. That composite is probably the original
    wiring (M). We do not use it. In Japanese it gives the same text as the single label
    (`PRVS_TEXT_3` + `BASE_AFFECT_TEXT_4` equals `AFFECT_ALONE_ATK_RATEADD_TEXT`). In English, our
    `PRVS_TEXT_<n>` ends in a comma with no space before the stat ("…remains,ATK+5.0％").
  - Every other affect has an `AFFECT_[COND_]STAT_OP_TEXT` label of the same meaning, already in
    English:
    - `ALONE`: "When only 1 team member remains, …";
    - `FULL`: "At full HP, …";
    - `FNT`: "When near death, …";
    - the per-type `BRAVE/INTELLI/TENACITY/UNITY/MAVERICK` damage lines;
    - damage dealt and taken;
    - critical damage, `{mag_Param0}x`.
  - The condition labels match the conditions. In the Japanese source, the `AFFECT_FNT_*` texts
    begin with exactly `PRVS_TEXT_2` (DYING), `AFFECT_FULL_*` with `PRVS_TEXT_7` (FULL_HP), and
    `AFFECT_ALONE_*` with `PRVS_TEXT_3` (ALONE).
- **What we send (ours).**
  - `affect_table`: each ability affect `DTAF_X` names `AFFECT_X_TEXT`, with `DYING` → `FNT` and
    `FULL_HP` → `FULL`. Every one is a real label (`real_l10n` checks them against the player's
    text.jp), so no rows are added to text.jp.
  - `affect_text_rule_table`: one `baseAffectRuleList` row per BaseAffectType we use, with slot 0
    `Combine`. For the two `*_STYPE_*` bases, slot 1 (the StatueType) is `Solo`, so different
    types never merge. There are no condition rows. The rules are ours: there is no source.
    `Combine` sums the same line across Minds, as the battle sums the affects.
  - Lines now show, e.g. "ATK+5.0％" for a ★3 ATK Mind at Lv1 (50 per mille). The plain stat
    labels have no Japanese, so they look the same in both languages. A leader ability gives one
    line per effect, e.g. "When only 1 team member remains, ATK +x%", and a crit line of 200 per
    mille reads "Critical damage dealt 1.20x".
- **Unverified (M).**
  - The text on a device: the font's `％`, line wrapping in the Mind box, and whether the support
    and pause screens print the same lines.
  - Whether `StatueInfoUIController` prints the leader ability through these lines or through its
    `ABI_LEAD_TEXT_*` description.
  - The original rules (our `Combine` and `Solo` choice).

## 9. Flat stats and Lv10 (Build 41)

- **Parser fix (ours, `build_minds.py`).** Lv1 HP/ATK/DEF are read from each effect's raw text
  after NFKC: the first flat effect of a stat with no basis and no condition. Conditional bonuses
  (ドドドモード時, 瀕死時, 敵を倒す度, 【波紋使い】の …) no longer count as the flat stat. Forms the
  old parser lost now parse: 'ATK50(MAX+100)', 'HP+ 480(MAX+720)' and the full-width ＋. This
  corrected Lv1 for 18 Minds, and `mind_focus` changes for 11 of them. Negative 【デメリット】
  values (3008, 7220) stay out until the owner decides.
- **More Minds.** A loose name key (no punctuation, ー, ―, …, ・, ~) adds 17 wiki records whose
  exact name differs from `MIND_NAME_<id>` only in punctuation. It is used only where the exact name
  matches nothing and the key is unique on both sides. These are 12 ability Minds and 5 skill
  Minds; the skill Minds then get their skills in mind_skills.json. 7 more candidates with no stats
  (4121, 7196, 7351, 7363, 7410, 7416, 7485) are printed and held until someone checks them.
- **Lv10 (`lv10`, `lv10Source`).** 156 Minds:
  - 147 from the wiki's MAX value. For 0013, 7020, 7197, 7202 and 3001 it is read from the effect
    text because the capture's value_max is empty.
  - 9 from the Diamond Records Preservation (PC) data where the wiki shows 'MAX+?' or no MAX: 7
    original-game screenshots at Lv10 (cited by sha256) and 2 from an archived translation. Where
    both have a Lv10, the screenshots agree with the wiki in all 54 cases.
  - A Lv1 that no source gives (0013, 7260, 7392, 7490) is round(Lv10 × 0.71), marked
    `lv1Source` jdr-default. 0.71 is the median Lv1/Lv10 of the wiki's ★3/★4 pairs.
- **What the client reads (H, 3.12 disassembly).** Per-level hp/atk/def in `MindInfo` (+0xEC/
  +0xF4/+0xF8) are inert. `CharacterStatus.SetStatueInfo` 0xF17DC4 reads only the statue's stats,
  and the Mind screen's `StatusParts` has only `rootObject` and `expPart`. `mind_info` now
  reports the level's values (linear Lv1→Lv10, `collection::mind_stats`), but this has no effect
  in the game. They would count in the action battle only through `MindInfo.abilityInfo` (+0x40).
  `ApplyEquipMindAbilityAffect` 0xF17864 passes it, the Mind's level and source 3 to
  `ApplyAbilityAffect` → `AffectStatus.AddAffect` 0x2062884, interpolating Lv1→Lv10. That needs
  flat `BASE_HP_CON`/`ATK_CON`/`DEF_CON` (1/3/5) affect rows, which we lack.
- **Build 43 (research-b43/links_traits_minds).** The individual Gamerch pages of the jdr-default
  Lv1 Minds (0013, 7260, 7392, 7490) and the held loose matches are stubs: cost, effect and MAX
  blocks are empty, and ShoutWiki and JoJoWiki have no pages for them. No value changes:
  minds.json is not rebuilt, the four Lv1 stay jdr-default and the PC Lv10 rows stay (no wiki value
  replaces them). Data only: 7260 ☆4 (as we have it), released 2017/05/29 from a campaign; 7485 and
  7351 appear in 2018/2 and 2017/8 Mind gachas, but their name, rarity and stats were not checked
  against the bundle, so the seven loose candidates stay held.
- **Build 44 (research-b44).** Data only for minds.json, which is not rebuilt (it needs the
  player's files for the `mim_<id>` bundle check):
  - 9 tactical skill Minds from in-game Mind detail screens (blogs_archives, high; docs/research/26
    §3): 4036 is ours (★4, cost 12, as we have it) and now gets its skill; 4131, 4132, 4137,
    4149, 4173, 4174, 4175 and one Diavolo Mind without an id are not in minds.json (no Gamerch
    record).
  - Mind 7535 (第5部アニメキャンペーンマインド; official_and_press, a 2018-07 press release on
    4Gamer): three effects (damage to Stand Users, ATK, statue EXP) and a campaign EXP bonus. It is
    not in minds.json either.
- **Held:** this abilityInfo route. How `AddAffect` applies a `*_CON` value in the action battle
  (flat units, any cap) and the `AFFECT_*_ADD` text label are unread. The tactical `dtAbilityInfo`
  stays as in §6.
- **Build 46 (v3 audit P9): one exception, Mind 2017** 「そこにシビれる！あこがれるゥ！」. Its
  `abilityInfo` is served inline (`isInit` true, abilityId `MIND_2017`, abilityLevel = the Mind
  level; action_abilities.json "minds", built by `build_action_abilities.py --minds` from the
  Gamerch ☆2 list, Wayback 20241110173914, Lv1 also on the v3 pack's screenshot v3_appliv_04):
  - 受けるダメージ+500.0% (MAX +300.0%) 【デメリット】 → `AF_VCT_DAM_RATESUB` (BASE_VCT_DAM_RATECON,
    a rate, not a flat `*_CON`) with p0 +5000 at Lv1 and +3000 at Lv10. `action_vocab.py` reads the
    '+' form as a demerit: positive p0, and a MAX smaller than Lv1 is accepted.
  - 3回だけ、ダメージを受けなくなる → `AF_BARRIER`, giveLimit 3 (the BARRIER op of Build 46,
    docs/research/30 §7).
  - Open: whether +500.0% gives 5× or 6× damage taken (the consumer is untraced); check the detail
    text ('+' sign) and the damage on a device. `dtAbilityInfo` stays DT_MIND_ATK_2 (no source gives
    the 3.12 tactical effect). Every other Mind still sends `abilityInfo` {}.
- **Skill-Mind cool-downs (Build 46, v3 audit P10).** The Gamerch capture's `skill_cooldown`
  column (minds.json, from the ☆4 Mind list, Wayback 20241110180500, 50 Minds) is the skill's
  クールタイム in whole seconds, sometimes in full-width digits ('５' for 4035). `build_skill_table.py`
  writes it to the Mind skill's `skill_data_table` row through mind_skills.json (19 rows change,
  e.g. 4060 SKILL_419_08 and 4004 SKILL_101_10 10 → 20). A statue page's printed cool-down wins over
  it. `skill_uses` is not used yet: uses and skillRate stay jdr-default.
