# Status

Newest build first. Nothing here is "fixed" or "working on device" until a device log shows it.

## Build 46 — battle checks from research pack v3 (branch `wip/b46`)

### What I sent
- Research pack revision 3 (private, `local/wiki-raw/research-2026-11-15-v3`): 40 proposed battle
  checks and 20 presentation states. All were audited against our server and the client and
  verified: 43 match, 16 differed, 2 need a device.

### What changed
- **DoDoDo reachable in action battles:** `oraGauge` per rarity (★3 1, ★4 2, ★6 3 from action-era
  status frames; ★5 3 and ★1/★2 1 are jdr-default); it was 0, so the mode never started. The
  per-type effects are the client's constant (docs/research/30 §8).
- **Quest Results:** the supporter in `supportUserInfo`; first clears pay 1 Diamond (item 10) per
  tactical stage; the 67 matched special rewards go in `starRewardList` on the first win with all
  three missions.
- **Kira 4190_13:** Skill slot SKILL_419_05; leader barrier, HP1 and last-survivor SP affect rows.
- **Tactical omens:** enemies with an SP row get `boss_interval_5_sp` (last area's first enemy) or
  `zako01_interval_2_sp`; SKILL_532_01 acts again (skillWait 0).
- **Minds:** 2017's damage-taken penalty and barrier; Mind skill cool-downs from Gamerch.
- Build number 46, server marker `JDR_EMBEDDED_SERVER_b046`.

### Open
- Team intro camera at action stage start (values unsourced; owner decision); story talk ids
  (research first); Unity/Solitary DoDoDo team effects (no source).

### Device checklist
- [ ] Action stage: the DoDoDo stock shows 1-3 per statue summed, the gauge fills and DoDoDo starts
- [ ] Quest Results: supporter shown; first clear gives a Diamond Coin
- [ ] Tactical boss: countdown then !! special; 5320_04 acts again after its time stop
- [ ] Kira ★5's Skill button in action battles

## Build 45 — the Notices page fills its box (branch `wip/b45`)

### What I showed
- Build 44 screenshot: the notice page was smaller, but still not fitting the box, with dark
  strips on both sides.

### What changed
- The page was inset by the whole extra width of the web view on each side (twice too much); it
  now reaches the box's thin inner border lines on both sides, measured on the S22 screenshot
  (docs/research/27 §2.4).
- `color-scheme: dark` made the web view paint its dark default (#121212) around the page; the
  page now asks for a light scheme, so the transparent web view shows the game there.
- Build number 45, server marker `JDR_EMBEDDED_SERVER_b045`.

### Device checklist
- [ ] Notices: the page fills the box; the strips beside it show the game, not grey or white

## Build 44 — the English UI fits: notices, titles, settings, dialogs (branch `wip/b44`)

### What I showed
- Screenshots of text overflowing its boxes, and the Notices page running past its box.

### What changed
- **Notices:** the game sizes its web view from the whole panel (immersive mode), so on wide
  phones like the S22 the window is about one camera-cutout wider than the box. The page now scales
  with the view, the web view's background is transparent (new scene edit kind `set`:
  `WebView_Info` `backgroundColor.a` = 0), and the painted page keeps to the box the game designed
  (docs/research/27 §2.3). Checked by rendering at the S22 size and others.
- **Text:** most overflowing labels wrapped below a one-line box, which also stopped the game's
  shrink-to-fit; they now shrink onto one line. Chapter and quest titles (stage list, START
  banner, pause header), System Settings rows, Town Info values, the AP timer and about 70 more
  labels found by a scan (docs/LOCALIZATION.md, Build 44).
- **Inbox:** the "Expires in" group is hidden on gifts without an end date.
- **Clear condition:** the stage text is now the clear-condition label ("Defeat all enemies",
  "Defeat the boss"), as the START banner shows, not the stage name.
- Build number 44, server marker `JDR_EMBEDDED_SERVER_b044`.

### Device checklist
- [ ] Notices: the page sits inside the box on the S22, with no white strip beside it
- [ ] The screens from the screenshots: titles on one line, settings rows, Town Info, AP timer
- [ ] Some labels shrink a lot (e.g. "Owned" in cost dialogs at 11 px): tell me any that read badly
- [ ] Pause menu and Quest Results show the clear condition

## Build 43 — two wiki research rounds merged (branch `wip/b43`)

### What I asked for
- Research agents on the wikis and other public sources for everything we still guess; then a
  second round. The PC playtest's author allowed reuse of what we took from it (CREDITS.md).

### What changed
- **Research** (private records in `local/wiki-raw/research-b43/` and `research-b44/`, each fact
  with its page, capture and access date, verified by a second pass): Gamerch (live and archived),
  JoJoWiki, ShoutWiki, the atwiki (pages and archived RSS feeds), the official in-game notice
  archive (jdr.channel.or.jp via Wayback), AppMedia, Bahamut, Reddit and a player blog.
- **Statues:** 3041_04 and 3180_62 sourced; Lv1 conflicts checked; traits for 277 of 292;
  tactical speed/evasion/accuracy/crit for 17 (sent in place of the fixed defaults).
- **Action battle:** wiki kits for 160 of 292 statues (+47), 10 held finishers resolved; 2 more
  action leaders.
- **Tactical:** 57 more skill cool turns, 10 more leader rows, assist conditions for 179 statues.
- **Story:** missions for 116 action stages; AP and level for chapters 23–28; rewards for 170
  tactical stages (1 Diamond Coin first clear); 1 Diamond Coin on action chapter finales.
- **Arena / Labyrinth:** season rewards follow the official ranking bands; Labyrinth 10/15/20
  floors by grade, +100 Mentality a day, room costs for 51 rooms.
- **JoJo Links:** 57 served (053, 064, 067, 076 added), 21 held.
- **PC-derived values:** the Mind capacity base of 16 is now wiki-sourced; 116 of 130 action story
  stages have wiki missions instead of the PC choice.
- Build number 43, server marker `JDR_EMBEDDED_SERVER_b043`.

### To confirm
- The Arena "gold ticket" read as item 282 and the top band's 10-pull paid as 10 single tickets.
- Six more skill Minds came from fixing the Mind-skill parser (the game's own labels).

### Device checklist
- [ ] Log: `[boot] jdr embedded build 43`
- [ ] Notices show the Build 43 post; Arena rewards and Labyrinth floors look right
- [ ] Action kits and leaders for newly sourced statues

## Build 42 — growth tree squares, shops, action missions and assists, Town unlocks, notices (branch `wip/b42`)

### What I asked for
- Build the six features from my PC-playtest handoff (`local/handoff/`, private), with our own
  English instead of the PC build's, plus the action-mode camera ids missing from our table.

### What changed (each checked against the 3.12.0 client first)
- **Growth trees:** every square kind the client labels (ids 1-5, 7, 9-14 from
  `ConvEffectIdToTextureIndex` 0xDECF3C and `GetTreeEffectName` 0xDECCB8): finisher level, Mind
  capacity (16 + opened capacity squares, never below today's 40), leader ability level (feeds the
  action leader ability), Diamond Coins, assist skill level, awakening. The board reaches column 13.
- **Action-battle assists:** `CalcBonusParam` reads its constants from the system config we send,
  so we now send 100 / 5 / 20 / 45 (10 % base, +2 % per 5 boosts, up to 100 %; Gamerch posts).
  The tactical formula does not read them.
- **Action-stage Quest Missions:** types 7 / 8 / 20 (all team members survive, defeat all enemies,
  use a Skill) with the game's own labels; cleared stars are stored and shown like tactical ones.
- **Shops:** the client's shops 2-6 with goods: Diamond Coin Exchange, Memory Ring Exchange, AP and
  BP recovery; paid with Diamond Coins, gold or Memory Rings; statues add a boost when owned, Minds
  arrive as new Lv1 copies. Prices are ours. Shop 1 (the store) stays empty offline.
- **Town:** one object per Town Rank from 2 (order borrowed from the PC playtest's trophy list);
  objects stay free, placement still needs Rank 8 as in the client.
- **Notices:** one collapsible post per build from `server/content/news.json`, inline CSS and
  script, nothing external; Maintenance and Other tabs use the same layout.
- **Action-mode cameras:** the script-camera ids the action-mode action sets request and our table
  lacked now have shots (329 sets); camsim passes.
- Build number 42, server marker `JDR_EMBEDDED_SERVER_b042`.

### Open choices
- Town objects below Rank 8 are owned but can't be placed until Rank 8.
- With the capacity floor of 40, the first 6 capacity squares change nothing visible.
- No Friend Point shop exists in the client; Expand Mind Box can never succeed at 999.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 42`
- [ ] Tree screen: new tiles with icons; opening capacity squares raises Mind capacity in Formation
- [ ] Shops list goods and buying works; action stages show three missions that light up
- [ ] Action formation shows a bigger assist share when boosted; action cameras follow smoothly
- [ ] Notices: posts open and close with a tap

## Build 41 — missing and guessed data filled, action-battle abilities and JoJo Links, tables built once per update (branch `wip/b41`)

### What I asked for
- Merge what we lack or only guessed, using the tables I extracted from a fan-made PC client
  (kept private in `local/pc-master/`, never committed), plus the action-battle cameras.
- Add the action-battle leader and assist abilities and JoJo Links as well.
- Build the master tables once per update, not at every start.

### What changed
- **The PC tables** turned out to be a fan rewrite's data: mostly wiki numbers and its own designs.
  They were used as a cross-check; every merged value comes from our own wiki data or the player's
  files, except 9 Mind Lv10 values from original-game screenshots, labelled as such.
- **Items:** 85 more (329 → 414), each with an icon and a name in the player's files.
- **Statues:** Lv1 rounds x.5 up like the wikis; 43 tree maximums; four 6-star statues had the
  tree maximum as Lv99; types and stats for 22 of the placeholder statues (3 more get their type).
- **Minds:** 17 more (417 → 434), 23 Lv1 fixes, per-Mind Lv10 stats for 156.
- **Assists and leaders:** conditions for 59 more statues (175 in all); 4 more leader rows.
- **Action battle:**
  - skill slots matched to the wiki properly (149 changes); the finisher plays each statue's
    original SP cinematic (the client picks the camera clip from the player's files; no table
    does, docs/research/30);
  - leader abilities (142 statues, applied to the whole team) and assist effects (104 statues) as
    the action battle reads them: inline per-mille params by ability level (docs/research/30 §7);
  - statue traits (261 statues) and 53 JoJo Links, active from the team's members or traits.
  - Left out until confirmed: gold/EXP bonuses, barriers, two-condition lines, 25 links.
- **Tables built once per update:** the versionfile, master tables and English file list are
  saved in the state folder (`generated/`) with a key made of the installed APK (path, size, time),
  the build number and the game files' record. A later start with the same APK reuses them
  (6 ms instead of a full rebuild, measured on the real files); an update rebuilds them.
- Build number 41, server marker `JDR_EMBEDDED_SERVER_b041`.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 41`; first start `generated bundles saved`, next start
      `... reused: built once for this APK`
- [ ] Action battle: the team leader's ability and JoJo Links show and apply; SP finishers play
      their cinematic (Polnareff, Kakyoin, Vanilla Ice and others)
- [ ] New items, Minds and corrected statue stats show in their menus

## Build 40 — a smoother battle camera (branch `wip/b40`)

### What the owner said
- Build 39: "much better this time"; the camera only needs smoothing a little more.

### What changed
- **Why the skill shots jerked** (docs/research/31 §8, Smoothing): the script camera moves its
  position and fov by `inter` once per frame but always aims straight at the shot's look point. A
  shot that changed pose under inter < 1 jumped its aim in one frame, then dragged the position
  behind; at the game's 30 fps the 0.09 glides also took twice as long as designed.
- **Every step has inter 1**, and every move is a timed, eased blend of sub-steps (the same at 30
  and 60 fps). The glide shots (111000, 131000, 131101 and the Stand push-ins, side glide and
  hold) start on the attack two-shot's own pose and ease into the shot in 0.6–1.0 s; the moving
  wide shots slow down into their hold instead of stopping dead.
- Cuts stay cuts, attacks stay on the two-shot, the win shot is unchanged.
- Build number 40, server marker `JDR_EMBEDDED_SERVER_b040`; `Node_el_camera_node_common 110 rows`.

### Device result (owner, no log sent)
- [x] "Everything looking mighty fine now": the camera angles match the original; more polish can
      come later.
- [x] The cut back to the battle view at the end of a skill stays as it is (the owner declined the
      glide patch).

## Build 39 — attacks on the client's two-shot; every win camera still (branch `wip/b39`)

### What the owner said
- Device recording of Build 38: the win camera was right for Jotaro, but completely off for
  Polnareff in an earlier run; it must look like Jotaro's for every character.
- The camera when you attack or get attacked is very off centre, either left or right. Still not
  good overall.

### What changed
- **Win camera for everyone:** Polnareff 3040's win appeal requests 101008, which Build 38 had
  given an attack wrap-up shot (a pull-out following the bones). Every id a win appeal requests
  (301–314, 101001–101028; 193 requests) now plays the still win shot.
- **Attacks on the client's own two-shot** (docs/research/31 §8): the screen centre is always a
  script shot's look point, and ours sat 1.8–3.2 m ahead of an attacker who strikes from 1–2.5 m,
  so the pair landed on one side. The client's Overview camera follows the midpoint of the
  attacker and its targets from the world −Z side and zooms with their distance: allies left,
  enemies right, centred, no cut, the measured original layout. `forceNormalCamera` 1 on
  `JDR_ATK_00` and every attack row turns script cameras off for the attack; skill rows set 0.
  This also removes the hard cut back to the turn view in the middle of each attack.
- **Skill shots:** 111000 / 131000 / 131101 (still requested by blue skills) look half way to the
  target; 131000 sits 0.6 m lower for Stands. Cuts inside skills are clean (0.001 s blend steps
  instead of 0.05 s, which showed in-between frames). The low behind shot no longer stands inside
  a Stand user's back, and plays one angle (the time stop had 7 cuts).
- Build number 39, server marker `JDR_EMBEDDED_SERVER_b039`; `Node_el_camera_node_common 54 rows`.

### Known trade-offs
- With script cameras off, an attack hit that would knock the target away plays the big-damage
  reaction instead (the client does the same on finishing blows).
- A few original units cut inside their normal attack (Abbacchio; a low party-side shot on some
  enemy attacks); every attack is on the two-shot now.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 39`, `Node_el_camera_node_common 54 rows`
- [ ] Attacks (yours and the enemy's): attacker and target side by side, the middle of the pair
      in the middle of the screen, allies on the left; no cut during the attack
- [ ] Skills: still cut, with no in-between frame; the time stop shows Jotaro and Star Platinum,
      not the back of his coat
- [ ] Win: still for every character (Polnareff, Jotaro, …)
- [ ] Any shot that looks wrong: its time in a recording and the statue's name

## Build 38 — the camera measured on every original action; a still win shot (branch `wip/b38`)

### What the owner said
- Build 37: the camera moves now, but cuts far too much; the win camera follows a bone instead of
  holding still while the character animates, though its framing is very close to the screenshot.
- Check the frames again and measure the videos with agents so it is a perfect match.

### What changed
- **Measured grammar** (docs/research/31 §7): six readers measured every tactical action of six
  original videos frame by frame (223 actions; background alignment to tell cuts from glides) and
  mapped the shots to the camera ids each action set requests. Normal attacks glide with no cut in
  92 % of cases; blue skills cut 3.5 times; SPs 5.7 with their cinematic.
- `build_camera_sets.py`: shots are step lists with their own `inter`: glides (0.09) for attacks,
  Stand attacks, follows and time-stop push-ins; cuts (1.0) for skills and SPs, with a second angle
  after 0.5–0.8 s as in the footage; rush chains; the 30 observed ids get their measured shot.
  Simulated cuts per action: attacks 0.02, blue skills 3.2, SPs 3.1 plus the cinematic wipes.
- **Win shot holds still**: the win sets take the bones' positions on the first frame
  (`flagBindBase`/`flagBindLookat` off). Its framing is unchanged.
- 101007 and 101008 play their measured action shots (mostly requested by skills and an attack
  wrap-up); the few statues whose win animation requests them get those shots for their win.
- Build number 38, server marker `JDR_EMBEDDED_SERVER_b038`; `Node_el_camera_node_common 58 rows`.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 38`, `Node_el_camera_node_common 58 rows`
- [ ] Normal attacks: the camera glides in towards the target and follows, with no cut
- [ ] Blue skills: about three cuts; SP skills more, around the cinematic
- [ ] Win: still while the winner poses
- [ ] Any shot that looks wrong: its time in a recording and the statue's name

## Build 37 — the battle cameras move: `inter` was 0 (branch `wip/b37`)

### What the owner showed
- Build 35 and the calibration Build 36: "no changes, still the same angles". A screenshot of the
  original's win shot: still while the appeal animation plays, the winner facing the camera, right
  of centre, thigh-up.

### What changed
- **Root cause** (docs/research/31 §2): `ScriptCamera.SetCameraInfo` (0xD6FE60) places the camera
  at `Lerp(current position, shot position, inter)` and the field of view the same way, every frame;
  only the rotation is set outright, as a look at the target. Every step we sent since the delta fix
  (Build 33, second package) had `inter` 0.0, so the camera never left the turn view's position
  and field of view; it only turned towards the attacker. That is why six packages with different
  numbers looked the same, why the first package (inter 1.2, a snap) was the only one that moved,
  and why the Build 34 win shot showed the winner's back: the camera stayed where the finish shot
  left it and turned to the winner. The client's own sample sets use 0.3, and 0.3 is its default.
- Every step now has `inter` 1.0 (cut to the shot, follow it exactly); the 16 world-view sets keep
  0.3. A test fails on any 0.
- **Win shot** from the owner's screenshot, checked by rendering the win-appeal clip: one still
  step, 2.4 m from the chest, 5° below, 16° to the side, the winner about 70 % across, framed to the
  upper thighs. Build 35's 180° turn is undone (it was read from the frozen camera).
- Build 36's calibration shot is gone (it had the same zero and could not have shown anything).
- Build number 37, server marker `JDR_EMBEDDED_SERVER_b037`; `Node_el_camera_node_common 20 rows`.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 37`, `Node_el_camera_node_common 20 rows`
- [ ] Attacks and skills: the camera moves to its own shot (low from the front side with the
      attacker at the left third, or over the shoulder) and back
- [ ] SP skills: several angles; big area hits from high up
- [ ] Win: still, the winner facing the camera, right of centre, thigh-up
- [ ] Any shot that looks wrong: its time in a recording and the statue's name

## Build 36 — camera calibration test (branch `wip/b36`)

### What the owner showed
- Build 35: "no changes, still the same angles", after six packages with very different camera
  values. The Build 34 recording does match Build 34's data once the target is read right (Jotaro's
  attack camera 131000 is requested by his Stand's action set with `targetMain` 0, so it anchors on
  the hovering Star Platinum: high and close behind Jotaro, as recorded). So either the later
  packages' data never reached the phone, or the game reads the values in a way our model does not
  capture. This build settles both with one unmistakable shot.

### What changed
- `build_camera_sets.py --calibrate`: every action camera id (207 of 267) plays one shot: 4.5 m
  from the acting unit's chest, 50° above, 40° to the right of its front, looking at its chest,
  45° field, held 2.5 s. The win, finish and boss shots stay Build 35's.
- What the device should show, and what each outcome means (docs/research/31 §4):
  - the camera high above and in front of every attacker, the attacker seen from above at the
    bottom of the screen, the target small beyond it: the data arrives and our conventions hold;
  - the same shot but behind the attacker, or on the far side, or below the floor: the data
    arrives; the named convention is inverted and the real shots are fixed from that;
  - the same angles as before: the phone is not using the new tables; then the log line
    `Node_el_camera_node_common N rows` (22 here) and `GET … (generated in_memory_master_data)`
    say whether the download happened.
- Build number 36, server marker `JDR_EMBEDDED_SERVER_b036`.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 36`, `Node_el_camera_node_common 22 rows`, the
      `in_memory_master_data` GET
- [ ] One attack and one skill: where the camera is (above / below, in front / behind, near side /
      far side), in words or a short recording

## Build 35 — battle shots measured on the original, the win shot faces the winner (branch `wip/b35`)

### What the owner showed
- A screen recording of Build 34 (private, `local/wiki-raw/device-rec/`): the angles still looked
  wrong. In it the battle shots do what our data asks (Jotaro's attack three-quarters behind him on
  the turn camera's side, 0:37-0:38; Speedwagon's SP from beyond the target, 0:41-0:42; the finish
  at ground level, 0:44-0:46), but the win shot (0:48-0:52) shows the winner from behind.

### What changed
- **Win shot turned around** (docs/research/31 §3): on the result pivot the winner faces away from
  the frame the battle shots use, so our "in front" landed behind. The result nodes are turned
  180 degrees about the winner (rotate.y + 180, offsets' x and z negated): low, tight, the winner
  right of centre and turned towards WIN!.
- **Battle shots measured on the original frames** (docs/research/31 §3): the owner then said the
  battle angles were still off from the videos. Measured on X9xSMXBpsQw 113-133, ZCUC-PwLXxA
  460-920 and X9xS 628, the original's main shot stands on the turn camera's side 45-60 degrees off
  the attacker's facing, low (about 1.1 m) and level, about 5 m away: the attacker at the left
  third head to feet, the target nearer at the right. The second is over the attacker's shoulder
  about 3.8 m back. Ours were perpendicular or behind, 2.6-4.6 m away and 1.6-2.0 m up (Jotaro cut
  off at 0:37). Attacks and skills now use these two (and a wider variant); SP skills add the low
  front close-up, the reverse and the high wide view. Field of view 36 degrees.
- Build number 35, server marker `JDR_EMBEDDED_SERVER_b035`; the log reads
  `Node_el_camera_node_common 21 rows`.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 35`
- [ ] Win pose: the winner's face and chest from below, right of centre, not their back
- [ ] Attacks and skills: the attacker at the left third head to feet, the target nearer at the
      right, a low camera; sometimes over the attacker's shoulder
- [ ] Battle: any shot that still looks wrong, with its time in a recording and the statue's name

## Build 34 — the last Build 33, numbered so it can be told apart (branch `wip/b34`)

### What the owner asked
- After the latest Build 33 package the cameras looked unchanged or worse; the owner suspected the
  old data was still in use. Every Build 33 package said `build 33` at boot, so the packages could
  not be told apart: number this one 34.

### What changed
- Build number 34, server marker `JDR_EMBEDDED_SERVER_b034`. No other change: the game data is the
  last Build 33 package's (`main` at the merge of Swarce/anotherrepo...#31).
- How to tell which camera data a phone runs: the log line `versionfile built: …` lists
  `Node_el_camera_node_common N rows`: 3 in Build 32, 21 in the first Build 33 packages, 19 in the
  "watched side" package, 27 now.

### Device checklist
- [ ] Log: `[boot] jdr embedded build 34` and `Node_el_camera_node_common 27 rows`, then
      `GET … (generated in_memory_master_data)` at each start
- [ ] If both are there and the cameras still look wrong: a screen recording (normal attack, blue
      skill, red SP; ally and enemy) with the statues' names, compared shot by shot with our data
- [ ] The Build 33 checklist below

## Build 33 — the original's camera, action battles, the research pass (branch `wip/b33`)

### What the owner asked and showed
- Build 32 worked. An action chapter loaded with no enemies, and nothing could attack.
- Match the original's cool turns; fill missing data with a wide research pass; the battle camera
  looks locked compared with the original (the owner's video research package: 77 observations
  from 17 original videos, frame by frame); then: what about the team screen and My Page cameras?
- First Build 33 package: most battle cameras stood very far away, under the ground or away from
  the character. Second package: still not right; the owner sent the full 2 fps frames.

### What changed
- **Battle camera** (docs/research/31): every attack and skill now cuts to shots on the acting unit,
  all from the side the turn camera watches (side-on two-shot, three-quarters behind, closer side,
  slightly low, high wide for big moves), as in the original footage; we had one fixed side view for all 245 camera ids the animations request. Win
  shot: a low chest-up push-in. Boss intro back on (chapter-final boss), with a crane-up camera.
- **Action battles** (docs/research/30): enemies spawn at the area scene's spawn points (we sent the
  wrong wave type and pivot), and statues get their attack, skill, SP and finisher (`skillList` was
  empty); skill roles, cool-downs and uses from the Gamerch pages for 109 statues.
- **Cool turns** as documented for the original (at the highest skill level): attack skills 3,
  time stops 6/9/10, heals 8, SP 5 with 3 uses; 24 skills with their own documented values.
- **Research pass** (5 agents, `local/wiki-raw/research-b33/`, private): stats for 60 more statues
  (206 of 292), assist conditions for 116, Mind costs per rarity, Reversal/chain/type-chart/assist
  tuning from the tactical-era atwiki (the chain bonus was ×1.01 by a unit slip), daily-quest
  numbers for 15 stages.
- **Camera fix after the first package** (docs/research/31 §2–3): the client builds each camera
  step by adding every later node to the first one, so later nodes are deltas. We sent absolute end
  poses, which doubled distance, angles and field of view on the second step. Sets now send a start
  node and a delta; simulated on the client's formula, every shot stays above the floor and close.
- **Shots from the full frames** (third package): the original's action shots all stay on the side
  the turn camera watches. Ours also looked from in front of the attacker and from beyond the
  target, and the client does not mirror every id for enemies, so 74 shots landed on the far side
  of the arena. The shot set is now only the footage's: side-on, three-quarters behind, closer,
  slightly low, high wide; straight behind for the ids the client does not mirror; the boss intro
  and finish framed for the enemy side.
- **Every frame read** (eight reviewers, 13,692 frames, docs/research/32): the original's shots
  depend on the action: attacks and blue skills stay near the default view, red SP skills cut
  between over-the-shoulder, low front, reverse, side and high wide angles. Each camera id now
  gets its shots from the skills that request it. AP past the rank table is rank + 19.
- **Win shot from the full frames:** tight head and chest from well below, the winner right of
  centre and turned towards WIN!, settling over 1 s (ours was head to waist, centred, barely low).
- **Team screen and My Page framing** (docs/research/31 §5): in the original the team screen shows
  every statue's head at about the same height, the leader's too; ours left short leaders low. My
  Page framed the leader from mid-thigh up, right of centre; ours stood 3.2 m away, feet in view.
  Heads are now lifted to the same height in every slot, and the My Page leader stands 1.8 m away
  with its head at the same place whatever its height (`myPagePos` per statue).
- Build number 33, server marker `JDR_EMBEDDED_SERVER_b033`.

### Device checklist
- [ ] My Page: the leader right of centre, thighs up, head in the upper part of the screen (not
      cut off, not under the menus); tapping the leader still reacts
- [ ] Team screen: the three heads at about the same height, the leader not lower than the others
- [ ] Normal attacks and blue skills: close to the default view, pushed in; red SP skills: several
      angles (over the shoulder, low front, reverse, high wide)
- [ ] Tactical battle: attacks and skills cut to close shots and back; enemies' turns too; no
      camera stuck after an action
- [ ] Chapter-final boss: the intro plays and the battle starts (no hang)
- [ ] Win pose: tight head-and-chest shot from well below, winner right of centre, settling in
      about 1 s
- [ ] Action chapter: enemies appear; attack, skill and SP buttons work; the area clears
- [ ] Skills come round more slowly (attack skills about every 4–5 turns at level 1)
- [ ] Log: no errors around battle start

## Build 32 — names that fit, a lighter APK, no Play Games (branch `wip/b32`)

### What the owner asked
- Long statue names spill over the "Stats" tab (Change Statue and the statue screens), and the
  Town list's values spill out of their bars; keep the names whole.
- Remove crash reporting, ads and other unused SDKs, and Google Play Games.

### What changed
- **Text that fits** (docs/LOCALIZATION.md, `ui_layout.json`). The labels were sized by a
  ContentSizeFitter that grew them by a line, so best fit never ran.
  - Statue names (16 labels): a fixed two-line box with best fit from 24 down to 12. Every
    English name fits at 16 px or more.
  - 31 one-line labels (Town policy, active hours and join requirement; filter checkboxes;
    follow buttons; others): a fixed one-line box with best fit.
- **`debloat`** (new patch, docs/research/29-debloat.md):
  - SmartBeat, Adjust and Play Games entry points stubbed. Play Games is never activated, so
    libgpg never loads.
  - The title's Play Games button stays hidden.
  - 27 manifest elements removed (Firebase, measurement, ads, sign-in, Play Games, Adjust,
    Growth Push), plus the push and phone-state permissions.
  - Firebase, SmartBeat and Play Games native libraries removed (about 8 MB).
- **Options menu:** the Achievements button is gone and the buttons after it move up one place
  (`ui_edits.json`).
- `GEN_VERSION` 4: phones rebuild their English files once.
- Build number 32, server marker `JDR_EMBEDDED_SERVER_b032`.

### Device checklist
- [ ] The game starts and logs in as before (no crash at start from the removed SDKs)
- [ ] Change Statue / statue info: long names (Kakyoin ~Conqueror of Fear~, DIO ~Feeling
      Absolutely "HIGH"!~) shrink or take two lines on the plate, not over the Stats tab
- [ ] Town "Pick Up" list: policy, active hours and join requirement stay inside their bars
- [ ] Title screen: no Play Games button; Options: no Achievements button, no gap in the grid
- [ ] Log: `l10n … N name box(es)` with N > 0, no `layout left alone` lines

## Build 31 — added portraits findable: object table sorted (branch `wip/b31`)

### What the Build 30 probe showed
- Both thumbnail bundles were rebuilt and downloaded (`[art] ui_statue_01: 53 image(s) …`,
  `ui_statue_00: 2 …`, then `GET /cdn/165e…6814` and `…6815`), and every probe slot stayed blank:
  even byte copies of real entries under a new name. 1000_04 and 1020_04 showed again.
- So the new entries were not found at all. Unity's `AssetBundle.Contains` (libunity 0x338aa0 →
  0x2c308c) looks the name up in the bundle's path and name tables, and the object behind it is
  then found in the serialized file by binary search over path ids. The engine writes object
  tables sorted by path id (ui_statue_00, ui_statue_01 and the thumbnails' own bundles all are);
  ours appended the new objects at the end with hashed ids, so they could not be found, and
  depending on where they fell some original ones could not either (1000_04 and 1020_04 in
  Build 28, not in Build 30).

### What changed
- `SFile::sort_objects` orders the object table by path id (the data stays in place);
  `add_thumbnails` calls it. `tests/real_portraits.rs` checks the table stays sorted.
- Probes removed; all 55 portraits back in `ui_statue_01`.
- Build number 31, server marker `JDR_EMBEDDED_SERVER_b031`.

### Device checklist (owner: "they show up fine now", screenshots of the statue lists)
- [x] The generated portraits show (1080_01, 1090_01–03, 1100_01–03 … in the first rows)
- [x] 1000_04 and 1020_04 still show

## Build 30 (probe, again) — the Build 29 probe never ran (branch `wip/b29-probe`)

### What the Build 29 log shows
- `[art] ui_statue_01: 0 image(s) in this rebuild, served as … md5 0a2f22b2…, already on the
  phone`: the Build 28 file. The art cache key held the images and `ART_GEN_VERSION` only; the
  images had not changed, so the phone kept its Build 28 rebuild and the probe code never ran.
  All slots blank as in Build 28.

### What changed
- The art cache key includes the build number (`art.rs` `digest_of`): every build rebuilds the
  art bundles once.
- Two more probe slots, in `ui_statue_00` (the pack moves them there): 1100_01, our rebuild;
  1100_02, a byte copy of st_1000_98's entry. The four Build 29 slots stay.
- Build number 30, server marker `JDR_EMBEDDED_SERVER_b030`.

### Device checklist
- [ ] Log: `[art] ui_statue_01: N image(s) in this rebuild` with N > 0, and the same for
      `ui_statue_00`
- [ ] Which of 1080_01, 1090_01, 1090_02, 1090_03 (ui_statue_01) and 1100_01, 1100_02
      (ui_statue_00) show a portrait

## Build 29 (probe) — why added portraits do not show (branch `wip/b29-probe`)

### What the owner reported (Build 28)
- The frames look right; the portraits still do not show. Blank too: 1000_04 (Lv50 +2) and
  1020_04 (Lv99), which have real thumbnails in `ui_statue_01`; 1000_28 from the same bundle
  shows.

### What the log shows
- `[art] ui_statue_01: … served as 165e175855561906137b6814.bytes (4827539 bytes, md5
  0a2f22b2…)`: byte for byte the bundle the rebuild here produces from the same APK's `art.bin`
  on the player's files. Its 220 entries all resolve (container → preload → TextAsset), and
  1000_04, 1020_04, 1000_28 and 1080_01 all decrypt to bundles whose sprites load (UnityPy).
- No Unity error in the log: the client fails silently.

### The probe
Four slots take a variant each (`art.rs` `PROBES`); the other 51 are built as in Build 28:
- 1080_01: the real entry of st_1000_89 copied byte for byte (shows that statue's face): tests
  adding an entry to the bundle.
- 1090_01: st_1100_89 decrypted and encrypted again by us: tests our encryption.
- 1090_02: st_2000_89 with only its names and serialized-file name changed (texture and .resS
  kept): tests the renaming.
- 1090_03: our full rebuild cloned from st_2000_28 (pixels RGBA32 inline, no .resS): tests the
  rebuild with another template than 1000_04.
- Build number 29, server marker `JDR_EMBEDDED_SERVER_b029`.

### Device checklist
- [ ] Which of 1080_01, 1090_01, 1090_02, 1090_03 show a portrait (a screenshot of the list)
- [ ] Do 1000_04 and 1020_04 still show blank?

## Build 28 — portraits: real frames, and a log line for the device (branch `wip/b28`)

### What the owner reported (Build 27)
- The portraits did not show in game (no log).
- The generated ones had tiny artefacts from other frames and portraits. Wanted: the original
  frame pixel for pixel, with only the inside removed, cut back to the frame's inner edge. The
  background is a game texture (the statue manage menu's background).

### What changed
- **Frames from a real thumbnail** (`render_portraits.py`, docs/research/28 §3): each portrait
  keeps one real thumbnail's frame, stars, badge and mark, pixel for pixel. A pixel is cut only if
  it is not art shared by that thumbnail's group, and the cut region is the part connected to the
  middle. Attributes for the grouping come from the badges (146/146 right).
- **Device log:** for `ui_statue_00`/`01` the server logs the images added and the file served
  (`[art] ui_statue_01: … image(s) …, served as … md5 …`).
- The standalone server's `--art <folder>` now also reads `thumbs/`.
- Background: still the fitted lattice; the game texture was not found yet (see below).
- Build number 28, server marker `JDR_EMBEDDED_SERVER_b028`.

### Device checklist (expected; to be confirmed on a device)
- [ ] The statue list shows the generated portraits; if not, the log's `[art] ui_statue_01:` line
      and any `[art] ... skipped` lines
- [ ] The frames look exactly like the real ones

## Build 27 — portraits for the statues that have none (branch `wip/b27`)

### What the owner asked
- Statues without a portrait in the inventory: generate one from the statue's menu/gallery pose
  (its face), with the frame around it like the other statues.

### What changed
- **Portrait tool** (`tools/content/render_portraits.py`, docs/research/28):
  - 55 roster statues have no `st_` thumbnail in the player's files (53 regular, 2 assist-only).
  - Each is rendered from its own model in its figure (menu) pose, framed on the head like the
    real thumbnails (calibrated against 32 of them).
  - It is composited over the attribute's diamond background, with the frame, gold stars, badge
    and "A" mark averaged from the real thumbnails that share them.
  - The output is a private art pack, `portraits.zip`.
- **Into the game** (`art.rs`):
  - a pack entry `ui_statue_01/thumbs/st_<id>.png` adds a thumbnail to `ui_statue_01` when the
    phone rebuilds it;
  - each new thumbnail is cloned from a real one (a full-quad sprite), renamed, given RGBA32
    pixels, encrypted with the asset key and listed in the bundle's container.
- **Patcher:** `--art` may be given more than once, e.g. the UI art and the portraits.
- `posing.py` holds the posing code; `pose_models.py` output is unchanged.
- Found while doing it: for nine statues the frame disagrees with our wiki rarity of 5
  (4011_15/16/18, 4130_25/26/28, 4170_15/16/18 have the 3-, 4- and 6-star frames). Not changed.
- Build number 27, server marker `JDR_EMBEDDED_SERVER_b027`.

### Device checklist (expected; to be confirmed on a device)
- [ ] The statue list shows portraits for statues that had none (e.g. 1080_01, 1090_01, 4220_73),
      in lists, team panels and the statue detail
- [ ] Original thumbnails unchanged; no load error or blank where a portrait was added

## Build 26 — the Town home connects offline (branch `wip/b26`)

### What the owner asked
- Opening the Town home while in a Town showed "Connection error, Error Code: E_00900030"
  (Build 25 device log and screenshot).

### What the log and the client show
- The log has `/clan/sync_server_info` answered, then no `[town] socket connected`: the client
  never opened the socket connection.
- E_00900030 is the client's `Socket.OnConnectError`, queued only by the catch in
  `SocketBase.Connect` (0xCADB70). That method replaces the address it is given with
  `Dns.GetHostEntry(ip).HostName` before `new TcpClient(host, port)`. For 127.0.0.1 that means a
  reverse lookup and then a forward lookup of the name. Unity 2018.4's libil2cpp does the forward
  lookup with `AI_ADDRCONFIG`. On Android that returns no IPv4 address when the phone has no
  network, so the lookup throws (inferred from the code; the log has no exception text).

### What changed
- **New patch `town-direct-ip`** (libil2cpp.so @0xcadda4, nine instructions → `nop`):
  `SocketBase.Connect` hands the IP string from `sync_server_info` straight to `TcpClient`. For
  an IP literal, `Dns.GetHostAddresses` returns the address without the resolver. The patch is
  fingerprinted (SHA-256 of the 36-byte site), post-checked, listed in the patch report, and can
  be turned off with `--disable town-direct-ip`. The server side is unchanged.
- Build number 26, server marker `JDR_EMBEDDED_SERVER_b026`.

### Device checklist (owner reported "everything works" on Build 26; no log sent)
- [x] The Town home opens while in a Town, with the phone online and in airplane mode; the log
      shows `[town] socket connected`; members walk; chat works
- [x] The Build 25 list below, still unconfirmed apart from the Town error

## Build 25 — Town, more events, skill Minds and links, Labyrinth grades, Arena BP, supporters (branch `wip/b25`)

### What the owner asked
- Build 24 worked. Build the remaining systems.

### What changed
- **The Town** (docs/research/24): a solo Town with AI members, all 27 `clan/*` routes and the
  Town home, which runs over the client's realtime socket (reversed; served on the HTTP port).
  Create or join one of 12 AI Towns, applicants and Sub-Masters, donations of Town Medals, levels
  that unlock objects, rewards in the Message Box. Fixed: the recommended-Town reply `{}` would
  have crashed.
- **Events** (docs/research/25): high-score events 560001/560005 (per-stage rules, bests, a
  ranking, a shop), a quiz event 50090 (answers from its scripts, certificates), bonus statues and
  Minds per event, campaign banners, nine events in all. Raids cannot appear: the raid screens are
  not in the player's files; the raid routes answer safely.
- **Skills and links** (docs/research/26): skill Minds in Mind frames 5 and 6 (87 Minds), skill
  levels from growth-tree squares (shorter cool turns), Mind Links (ATK/DEF/HP), time-stop skills
  for DIO and Jotaro. JoJo Links are action-battle only in 3.12 and stay off.
- **Labyrinth** (docs/research/22): Beginner, Intermediate and Advanced dungeons; an unfinished
  battle or Tarot pick can be resumed (story battles too).
- **Arena BP** (docs/research/23): battles cost BP, team costs rise and fall, BP regenerates;
  Colas and Diamond Coin refills.
- **Assist-only statues** (docs/research/19 §6): 26 join the collection, usable only as assists.
- **AI supporters** (docs/research/27): five a day; their leader ability helps in tactical battle.
- **Daily**: the Friend Point summon has a free draw a day.
- **Notices** (docs/research/27): the News screen shows this build's notes and offline pages.
- Every new reply is walked in tests against the client's own class fields.
- The feature audit (docs/research/14) is refreshed.
- Build number 25, server marker `JDR_EMBEDDED_SERVER_b025`.

### Device checklist (owner reported "everything works" on Build 26; no log sent)
- [x] Town: create one, and join an AI Town; the Town home loads with members (where do they
      spawn?); chat; donate Town Medals; level rewards in the Message Box
- [x] High-score event: the scoring rule before battle, the score and best on the result screen;
      the quiz event; event bonus units
- [x] A skill Mind in frame 5/6 adds its skill in battle; DIO's time stop
- [x] Labyrinth grades; leave a battle and resume it from My Page
- [x] Arena BP: costs, the BP dialog, recovering with a Cola
- [x] Assist-only statues as assists; AI supporters in the quest support list
- [x] News: the Updates tab shows this build's notes

## Build 24 — Arena fix, ability effect lines, assist abilities, the loading atlas (branch `wip/b24`)

### What the Build 23 device test and owner showed
- Everything worked except the Arena, which loaded forever (device log: a NullReferenceException
  in `PvPHomeData.SetRewardInformation`).
- Build the rest of what was pending.

### What changed
- **Fixed: the Arena home hang.** The reward panel builds each reward's thumbnail from
  `ItemInfo.icon`, which our reward items did not send. Every reward and goods item set
  (missions, Labyrinth, Arena, events, shops) now sends a complete ItemInfo.
- **Ability effect lines** (docs/research/16 §8): Mind detail, leader ability, formation, pause
  and support screens show effect lines such as "ATK+5.0％". Our `affect_text_rule_table` fills
  the table the game ships empty, and every ability affect names an existing game label.
- **Assists** (docs/research/19 §5): assist abilities (16 shared rows; 35 statues from ShoutWiki,
  the rest a default; ours) and the assist character's skill (button 6, the statue's own normal
  skill; ours). The 3.12 tactical battle never applies assist abilities, so the server copies a
  seat's active ones onto the seat statue's own abilities (ours).
- **The redrawn loading-screen atlas** is applied in the APK: the patcher asked for a Sprite type
  the file does not have. It now asks only for the types each file has and proves every object
  round-trips before editing.
- **Arena, finished** (docs/research/23):
  - `/pvp/home` sent `pollingTimes 0`: the client re-polls every frame with the buttons locked.
    It now sends 30 s (ours); likely a second cause of the hang.
  - Rankings: the Arena board ranks the player among 999 AI rivals per season, and event 50045
    has its own board (the three `event/get_event_ranking_*` routes).
  - Defence: after 15 minutes away, up to 3 simulated attacks on the Arena teams, shown as the
    client's defence messages.
  - Crazy Diamond: a gauge filled by durability lost; when full, the Full Revive button revives
    every resting team.
  - A battle that was started and never ended counts as a loss, with the client's
    "connection lost" notice. Win streaks raise ATK/DEF (+2% per win, up to +10%).
  - Every Arena and ranking reply is checked in tests against the client's own class fields: no
    string, list or object it reads is missing or null.
  - The values are ours.
- Build number 24, server marker `JDR_EMBEDDED_SERVER_b024`.

### Device checklist (expected; to be confirmed on a device)
- [ ] The Arena home loads; opponents, a battle and its result
- [ ] Mind detail shows its effect line ("ATK+5.0％" etc.); leader abilities show theirs
- [ ] A team with a leader assist: the Assist button in tactical battle and its skill; battles
      without assists unchanged
- [ ] The loading screen shows the redrawn English atlas
- [ ] Arena rankings (top 100 and around me); event 50045 ranking button
- [ ] After 15+ minutes away: defence messages on the Arena home; Full Revive when the gauge is
      full

## Build 23 — full retranslation with the story, Labyrinth, Arena and the remaining systems (branch `wip/b23`)

### What the owner asked and sent
- 46 more redrawn images (all merged; the art pack now has 510).
- Build everything not built yet.
- A full retranslation that reads like an official Bandai Namco localization, text only; for the
  art, a list of the images whose wording should change, with suggested text.

### What changed
- **Retranslation** (docs/LOCALIZATION.md, "The Build 23 retranslation").
  - Every string retranslated from the Japanese: 30,719 unique strings, 65,428 entries.
  - A style guide and glossary based on Bandai Namco's English JoJo and mobile games. Original
    Stand and character names and "Menacing", by the owner's choice.
  - **The story is in English for the first time**: 14,259 dialogue lines from 1,609 scene
    bundles (new `script:` keys).
  - UI labels checked against their room; 55 shortened.
- **Art.** All 510 redrawn images reviewed against the new style: 422 kept, 80 sent back as a
  correction kit with suggested text (private), 8 ruby letters blanked.
- **Labyrinth** (docs/research/22): the tile opens; 20 floors of rooms that reuse tactical stages,
  Mentality (300, refilled daily), 3 Souls, Tarot select and flip, rewards in the Message Box on an
  escape or a full clear. Contents and rewards ours.
- **Arena** (docs/research/23): an always-open season against AI teams built from the roster (the
  2019 rule set): a separate Arena roster, opponents and shuffle, durability and rest, Fever,
  streaks, point and season rewards in the Message Box. Values ours.
- **Mind levelling** (docs/research/16 §7): Minds level up with Mind medals or other Minds, with the
  client's EXP and gold rules. It crashed before (empty reply).
- **Auto team** (the auto formation popup): the best three statues by total, ATK, DEF or HP, with
  Minds.
- **Friend Points**: 10 per quest clear and from missions; the Friend Point Mind Summon.
- **Growth tree costs**: each square costs a tree material of the statue's colour and gold; fork
  squares need an Expansion Key (amounts ours).
- **Event point rewards**: event 50045 earns points; its ten rewards arrive in the Message Box as
  the points reach them.
- Not built: the Mind/ability effect line (the client's effect text rules ship empty), assist
  abilities and skills, Arena defence against other players, rankings.
- Build number 23, server marker `JDR_EMBEDDED_SERVER_b023`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Menus, items, skills and missions read in the new English; story scenes show English dialogue
- [ ] No label spills out of its box (Town, Summon, Options and Team screens especially)
- [ ] Labyrinth: the tile opens; pick a room, Tarot, battle, next floor; escape pays into the
      Message Box
- [ ] Arena: the button on My Page; opponents; a battle and its points; durability and rest
- [ ] Mind levelling with a Mind medal and with a Mind; no crash on the result screen
- [ ] Auto team fills three statues and Minds
- [ ] Friend Point Mind Summon after a few quest clears
- [ ] Growth tree squares show and take their costs; a fork square needs a key
- [ ] Event 50045 shows points; rewards arrive in the Message Box

## Build 22 — Message Box, Mind abilities, assists, event exchange, box and Count Up summons (branch `wip/b22`)

### What the owner asked
- Fix the "SUCcess" lettering and look for leftover Japanese art (summons, events and others).
- Continue with the Build 22 features: Mind abilities, assists, Message Box, event exchange, box
  and Count Up summons.

### What changed
- **Art** (outside the repo; the player's art pack).
  - "SUCCESS" letters rescaled to one height in all three result sets.
  - A private redraw kit for the 71 images that still show Japanese, with sizes, meanings and
    instructions.
  - The duplicate-summon caption was not found in any text table, code string or texture.
- **Message Box** (docs/research/18).
  - Waiting and received tabs, pages, receive one or all.
  - Mission rewards go there, as the Missions screen says, plus a one-time welcome gift
    (100,000 gold and 500 Memory Rings).
  - The Home badge counts waiting gifts.
- **Mind abilities** (docs/research/16 §6).
  - Equipped Minds now raise HP, ATK or DEF in tactical battle: +2/3/5/8% by rarity (ours; no
    numbers survive).
  - The Mind detail screen's effect line stays blank (the game has no plain "ATK +x%" label).
- **Assists** (docs/research/19).
  - Up to 3 assist statues per team seat: equip, move, clear.
  - They add a share of their own stats in tactical battle (the client's formula, our
    constants).
  - Assist abilities and the assist character's skill are not built yet.
- **Event exchange** (docs/research/20).
  - Event Home's exchange button opens a shop of materials priced in Fight Coins.
  - Each event-quest clear drops 20 Fight Coins.
  - The currency and goods are ours.
- **Box and Count Up summons** (docs/research/21).
  - Statue Box Summon: 50 statues per box (1 five-star), with Reset and Box Status.
  - Count Up rounds 1–5. A round ends after 20/30/50/50/50 pulls, and its Golden Summon Ticket
    arrives in the Message Box.
  - The ticket button draws one statue of four stars or better.
  - Round 5's 10x ends in a five-star.
- Build number 22, server marker `JDR_EMBEDDED_SERVER_b022`.

### Device checklist (expected; to be confirmed on a device)
- [ ] "SUCCESS" letters are even on the level-up result
- [ ] Message Box: the welcome gifts show; receive one and all; the received tab; the Home badge
- [ ] A mission claim puts its reward in the Message Box
- [ ] An equipped Mind raises the statue's stats in a tactical battle
- [ ] Assists: equip, move and clear on the team screen; the team still loads into battle
- [ ] Event Home shows the exchange button and the Fight Coin count; an event clear adds 20; a buy
      works
- [ ] Box Summon: pulls lower the count; Box Status opens; Reset refills
- [ ] Count Up: after 20 pulls round 2 shows; the ticket is in the Message Box; the ticket button
      draws

## Build 21 — Missions, Mind equipment, items and enhancement (branch `wip/b21`)

### What the owner asked
- Start building the systems the audit found empty or stubbed.

### What changed
- **Items and enhancement** (docs/research/15).
  - 327 real items: each has an icon and a name in the player's files.
  - A one-time starting stock (materials, turtles, tree materials, keys, 3,000 Memory Rings) and
    1,000,000 gold, for testing.
  - Statue enhancement with materials uses the client's EXP (×1.2 matching attribute, ×5
    platinum) and gold arithmetic; turtles add a boost.
  - Fixed: every material cost 1 gold (gold ratio 0); it now costs as listed.
  - The Ring Exchange sells materials for Memory Rings.
- **Mind equipment** (docs/research/16).
  - Minds are equipped on team seats: slots 1–4, capacity 40.
  - Moving a Mind to another seat of the team takes it off the first; "remove all" works.
  - Locked slots, unknown Minds and capacity overruns are refused with the game's own messages.
  - Fixed: tapping the heart (lock) crashed the client; it now stores the lock.
  - Equipped Minds do nothing in battle yet: 3.12 uses only Mind ability rows, which come later.
- **Missions** (docs/research/17).
  - Daily missions (clear 1/5/10 quests, earn 100/200/300 EXP) and 14 regular missions, with the
    game's own text and the wiki's rewards.
  - The server counts progress; daily missions reset at 04:00 JST.
  - Claim one or all; the Home badge shows claimable missions. Rewards arrive on the account
    directly (the message box is not built yet).
- Build number 21, server marker `JDR_EMBEDDED_SERVER_b021`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Items list shows materials and rings; enhancing a statue with medals raises its level and
      costs gold
- [ ] A turtle of the statue's rarity adds a boost (+1)
- [ ] Ring Exchange lists goods; buying takes rings and adds the item
- [ ] Equip, move and remove Minds on the team screen; the heart lock works without a crash
- [ ] Missions: today's dailies; a quest clear makes "Clear a Quest" claimable; claim and claim
      all; the Home badge

## Build 20 — Reversal, daily and event quests, research audit (branch `wip/b20`)

### What the owner asked and sent
- Daily quests, event quests and campaigns enabled, to test more content.
- A research pack (118 documented behaviours) and 13 more redrawn tip pictures.

### What changed
- **Audit** (docs/research/14). Every documented behaviour is mapped to our code, with
  priorities.
- **Reversal on** (docs/research/11 §5).
  - The gauge fills from skills (10/15/20%), hits taken (10%) and statues lost (25%).
  - Reversal gives 3 actions at 10× speed with no cool-downs; a boss kill in the last area turns
    the remaining actions into overkill.
  - Field meanings are from the client; the values are ours.
- **Quest Select** (docs/research/13): today's Daily tile, four Event tiles and their Campaign
  Info entries.
  - 72 daily and event chapters and 222 stages, with the game's own names and banners.
  - Stages use story maps; enemies and rewards are ours.
- **Summon:** the tenth draw of a 10× summon is the guaranteed slot (★4 98.5%, ★5 1.5%; launch
  guide).
- **Art pack:** 13 more tip pictures (32 of 66 now redrawn). These say "Fighting Spirit" where the
  rest of the game says "Spirit".
- Build number 20, server marker `JDR_EMBEDDED_SERVER_b020`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Reversal gauge fills; tapping it at 100% gives extra actions; a boss kill in Reversal shows
      overkill
- [ ] Daily Quests tile shows today's banner and its two quest lines; stages play
- [ ] Event tiles open Event Home with their chapters; stages play and return to Event Home
- [ ] Campaign Info shows the banners; a tap opens a page
- [ ] New tip pictures on the loading screen

## Build 19 — English that fits the UI (branch `wip/b19`)

### What the Build 18 device test and owner showed
- The team view works.
- Some English overflows its UI, and some UI shows no text at all.

### What changed
- **Measuring (new `tools/l10n/ui_fit.py`).** Every one of the 4,863 `UI.Text` labels in the
  player's UI bundles is laid out the way Unity's text generator does it: the box comes from the
  prefab's RectTransforms, and the text is measured with the label's own font from the player's
  files (FOT-NewRodin Pro, FOT-Matisse ProN, IPAex Gothic), with wrap, line height and best fit.
  The original Japanese fits in 98.2% of the measurable labels, which checks the measurement.
  - It includes 402 text-table rows that labels show through `BaseTextBox.defaultTextLabel`.
  - Labels that size themselves (a ContentSizeFitter or a layout group) are compared with the
    room the Japanese and the button art leave.
- **Shorter English** where it overflowed (docs/LOCALIZATION.md, "Fitting the UI"):
  - 89 UI labels, for example "Ability Description" → "Ability Info",
    "Commercial Transactions Notice" → "Legal Notice", "Summon Details" → "Details",
    "Withdraw Application" → "Cancel" and "Achievements" → "Records";
  - about 3,000 text rows by consistent rules: "X Stone Shard" → "X Shard", "Calendar Slab" →
    "Slab", Easy/Normal/Hard for 初級/中級/上級 (only where the Japanese has them), "Tarot: …",
    "Memorial Mind", "Elite Raid", (S)/(M)/(L)/(XL) in buffs and skill texts, shorter skill
    categories ("• Fire attack on one foe"), and a few menu, shop, Town and login-bonus labels.
- **Best fit for runtime labels.** Until now only labels whose baked text we replaced could shrink.
  The new `server/content/l10n/ui_layout.json` (label ids only) gives best fit to 1,015 labels
  that the game fills at runtime. It also gives wrap and best fit to 23 labels that spilled
  sideways. All of them are in bundles the server already rebuilds; the generator version is 3,
  so cached English bundles are rebuilt once.
- Remaining: 11 self-sizing labels within about 6% of their room, and 4 labels that shrink to
  54-71%.
- **Second device test (screenshots).**
  - Empty star rows in the stage window and on the results screen, and a blank tip board on the
    loading screen: the server sent `starList: []` and `questTips: {}`.
  - Tactical stages now carry three missions: clear the quest, all members survive, and clear
    within N turns. They use the game's own mission labels, the client checks them itself, and
    the stars stay lit per stage once cleared.
  - Each stage also has a loading tip: one of the game's 66 tips with a title, text and picture
    (docs/research/11 §4).
- **Win shot** (the owner asked to redo the win poses).
  - The result camera aimed at a fixed 2.2 m, so winners sat low in the frame and small ones left
    it.
  - It now follows each winner's chest and neck bones from 3.2 m (docs/research/12 §5).
- **Art pack:** "First Clear Rewards" runs into the "Special Rewards" tab.
  - It is the redrawn sprite `ui_bizarre/sprites/Bizarre_005_lbl_000_2.png` (174×40). The
    original lettering also spans the full width.
  - A redraw with about 12–15 px of free space on the right (or "First Clear") fixes it.
- Build number 19, server marker `JDR_EMBEDDED_SERVER_b019`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Menus, buttons and popups: no text over the button art or outside its box
- [ ] Labels that were blank now show text (please name any that are still blank)
- [ ] Long names (skills, Minds, places) shrink to fit instead of overflowing
- [ ] Stage window and results: three mission rows with text; stars light for cleared missions
- [ ] Loading screen: tip title, text and picture
- [ ] Win screen: the winner centred, small characters in frame

## Build 18 — team view fixed, research data merged (branch `wip/b18`)

### What the Build 17 device test and owner showed
- Everything works, but team-screen statues were sometimes out of frame or T-posing.
- The owner gathered a research collection with an outside assistant (statues, systems).

### What changed
- **Team view** (docs/research/12 §7).
  - The bust-up pose clip is chosen by rarity. Statues with no wiki rarity (we defaulted to 4,
    which has no clip for 16 of them) now take a rarity whose pose clip exists in the player's
    files (120 statues).
  - Each statue is framed from its actual team pose: the pose is evaluated and skinned from the
    player's files, the head is centred over its slot (`teamPos.x`), the head bone sits at
    1.45-1.70 m (scale 50-150%), and very short figures are lifted (`teamPos.y`). This replaces the
    first pass, which used bind-pose heights; the device still showed statues off centre.
- **Research collection** (docs/CONTENT.md):
  - stats for 5 more statues (145 of 266 now have wiki stats), cited per ShoutWiki page;
  - 11 existing matches confirmed with identical numbers;
  - evaded hits deal 1/4 damage (wiki).
- Build number 18, server marker `JDR_EMBEDDED_SERVER_b018`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Team setup: no T-poses; small models (Iggy, Pet Shop, Enya, Shigechi) and Tarkus framed
- [ ] Star counts look right for the statues whose rarity now comes from the files

## Build 17 — every visible text in English, Stands no longer overlap their user (branch `wip/b17`)

### What the Build 16 device test and owner showed
- Attackers stop in front of their target, but Stands sometimes overlapped their own user.
- Draws and their cutscenes work, and the win quote shows.
- Some text was still Japanese: loading screen text, minor descriptions and buttons. It is real
  text, not art.

### What changed
- **Stands** (docs/research/12 §6). A Stand appears on its user and rushes about 2 m forward,
  stopping 1.05 m from the target. Stand users now stop 2–2.5 m away; units without a Stand stop
  1.2–1.5 m away.
- **The last text** (survey: 0 Japanese left in the exported UI; the 883 "Japanese" labels the
  check reported were empty runtime-filled fields):
  - The 356 chapter-description and dungeon-UI rows are translated. All 51,081 text-table rows
    are now English.
  - New patch `english-apk-text`:
    - It rewrites the 72 Japanese labels in the 11 scenes built into the APK (loading overlay,
      download screen, title, save select, errors). It reads and writes them field by field and
      refuses anything else; other objects stay byte-identical.
    - It also rewrites 22 visible C# string literals (Follow buttons, rank and days-left text,
      "until" dates, "Saving...", yen, purchase errors). Literals longer than the original are
      relocated in global-metadata.dat.
    - Every site is checked against its source hash, and a post-check confirms 72 of 72 labels
      and 22 of 22 literals.
  - The `minigame_01` hand names are exported and translated (33 bundles are rebuilt).
  - `l10n_check.py` counts empty labels separately and fails on any Japanese UI text.
- Build number 17, server marker `JDR_EMBEDDED_SERVER_b017`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Stands rush out in front of their user
- [ ] The loading overlay, download screen, title and save select are in English; the long
      download paragraphs fit their boxes (best fit is off)
- [ ] Follow buttons, PvP rank text and banner dates are in English

## Build 16 — the full non-story translation, attack spacing, draw buttons, win quotes, a real tree (branch `wip/b16`)

### What the Build 15 device log and owner showed
- Battles are seen from the side, but attackers walked into their targets.
- Summon, Shop, the growth tree and the dictionary open, but Summon had no draw button.
- The growth tree works but should be a real tree.
- The win screen showed placeholder quotes.
- Owner's request: finish the text translation, minus the story.

### What changed
- **Translation.** 17,151 more rows are in English: effects and buffs, achievements and missions,
  campaign/inbox/login-bonus messages, skill texts and categories, item/mind/character
  descriptions, win quotes, and Town/glossary/tips.
  - The six batches follow local/l10n/GUIDE.md and the glossary, and were checked for
    placeholders, line breaks and leftover Japanese.
  - 50,725 of 51,081 text rows are now translated. The 356 left are story: chapter, event-chapter,
    daily and dungeon scene text.
- **Attack spacing.** Skill `dtRangeMin`/`dtRangeMax` are centimetres
  (`CharacterProxy.SetSkillTargetPos` 0xEE9304); 0/0 walked attackers into the target's centre.
  - Melee now stops 1–1.5 m away, bullet users 4–8 m, and heals move only when the ally is far.
  - Move ranges and the bystanders' escape distance are also centimetres, and are fixed.
- **Summon buttons.** Pay type Cash (4) draws no play buttons (jump table 0x223E70C); the banners
  now use Free (2) at price 0.
- **Win quotes.** `battleResultComment` is the game's own `Result_Chara_Comment_<statueId>`
  label (264 statues), now translated.
- **Growth tree.** Three branches from the start square (ATK, HP, DEF), with forks.
- Build number 16, server marker `JDR_EMBEDDED_SERVER_b016`.

### Device checklist (expected; to be confirmed on a device)
- [ ] Attackers stop in front of their target
- [ ] Summon shows single and 10-draw buttons, and a draw plays
- [ ] The win screen shows the character's quote in English
- [ ] Skill, effect, item and achievement texts read in English; the growth tree branches

## Build 15 — battle from the side, menus open (branch `wip/b15`)

### What the Build 14 device log and owner showed
- The Growthbeat crash is gone, the results screen works, and specials work.
- Battles were seen from behind, and the win shot was wrong.
- Summon, Shop and the growth tree loaded forever ("probably a lot of menus").

### What changed
- **Battle camera** (docs/research/12 §5).
  - The turn camera is world-fixed on −Z, so the teams now face each other along X: players on the
    left, enemies on the right, spread in depth.
  - Camera sets now cover all 266 ids the statues' animations request. A missing id had frozen the
    camera. Shots use a side view, and the win uses a close three-quarter shot.
- **Menus** (docs/research/13):
  - Summon: a statue and a mind banner, free draws by the published rates.
  - Shop: opens with one shop and no goods.
  - Growth tree: a generated tree per statue; squares are free, saved, and add stats.
  - Dictionary: every statue and mind.
  - Enhance, evolution, sell, inbox and trophy claims, and protect/sort: stubs, so the screens open.
- **Profile:** `user/update_comment` saves the profile message.
- Build number 15, server marker `JDR_EMBEDDED_SERVER_b015`.

### Known gaps
- The shop sells nothing yet.
- Enhance, evolution and sell change nothing (no items or materials yet).
- The tree layout and the camera shots are ours.

### Device checklist (expected; to be confirmed on a device)
- [ ] Battle seen from the side; the win shot shows the winner
- [ ] Summon opens, and a single and a 10-draw play their animations
- [ ] Shop, growth tree (open a square: stats rise) and dictionary open
- [ ] The profile message is kept

## Build 14 — results screen, specials for every team, leader abilities, no Growthbeat (branch `wip/b14`)

### What the Build 13 device log showed
- Battles finish, all animations play, and normal skills work.
- The results screen hung: a NullReferenceException in `BattleResultHighScoreUIController.Setup`.
- Special skills could not be used.
- Owner's request: stub the Growthbeat crash at startup.

### What changed
- **Results screen:** `bizarre_end` sends `oldEventRankingResultInfo {point 0, eventDataList []}`.
  The high-score panel reads that list without a null check (0xC0D4B4).
- **Specials:** no client gate blocks them for our data. The default team's statues simply had no
  special, because their second skill's text fell outside the damage/heal classification. Skills
  with no damage, heal or buff wording are now sent as single-target hits, so 237 of 266 statues
  have a special (229 with two extra skills). A special has 3 uses per battle; empty specials
  refill only in reversal mode, which is off.
- **Leader abilities** (docs/research/12 §4): 88 statues get `DT_LEAD_<statueId>`, with the
  wiki's numbers in client-verified per-mille units and 21 new affect rows. The leader's ability
  applies to the whole team.
- **`no-growthbeat` patch** (owner's request): `GrowthbeatBehaviour.Awake`, `SendTag` and
  `SendEvent` return at once (fingerprinted, with a post-check, `--disable no-growthbeat`).
  The SDK is never started, so its thread no longer crashes offline and nothing is tracked.
- Build number 14, server marker `JDR_EMBEDDED_SERVER_b014`.

### Device checklist (expected; to be confirmed on a device)
- [ ] No Growthbeat FATAL EXCEPTION in the log at startup
- [ ] The results screen continues after Confirm
- [ ] The special-skill button works for Jonathan, Jotaro and Josuke
- [ ] Leader ability effects (e.g. HP up) show in battle stats

## Build 13 — the master data filled (branch `wip/b13`)

### What the owner asked
"Implement everything missing in the master data table minus the dead one" (`signboard_table`).

### What changed (docs/research/12)
- **Startup tables (11):**
  - glossary (167 terms);
  - characteristics;
  - full 6×6 type-affinity matrices (the game's own chart, our percentages);
  - ora-ora mode (the client's constants);
  - affects (the 3 the client names);
  - Towns (levels and objects);
  - effect reduction, status abnormality and characteristic skills (neutral).
- **Battle tables (11):**
  - tactical and action reaction tables: hit and death animations. Without the death rows a killed
    unit was never retired, so battles could stall;
  - `model_table` (210 models);
  - `bullet_parameter` (394 bullets; 7 statues' attacks fired bullets that died at launch);
  - action-battle damage, combo and PvP status parameters.
- **Core tables:**
  - script cameras for every camera id the client hard-codes. Without them the tactical stage
    finish and result probably wait forever;
  - team rank (the client's formula, our thresholds);
  - mind levels;
  - the classic skill table (1,109 rows by label key).
- **Tactical skills:** 382 normal and special skills (188 statues get 2 extra buttons, 73 get 1),
  with the game's own names, texts, categories and animations. The damage rank table now has 256
  entries, so a skill's rank sets its power (attack ×1.0, normal ×1.25, special ×1.5).
- **Left out, with reasons in doc 12:**
  - `statue_special_scene_data_table`, `assist_ability_condition_table`,
    `map_gimmick_pattern_table`, `affect_text_rule_table`, `action_branch_data_table`: empty, since
    no source exists and a wrong row can crash or spawn the wrong actor;
  - `skill_create_character_table`, `additional_statue_load_table`: absent; summon and preload
    only, no source;
  - leader abilities: pending until their value units are verified.
- Build number 13, server marker `JDR_EMBEDDED_SERVER_b013`.

### Known gaps / risks (expected)
- The statue-to-skill pairing is inferred (a variant may show a sibling's move).
- Special skills might need a gauge or cut-in camera we have not traced. If they stall, they can be
  sent as normal skills.
- The affinity percentages, all tuning numbers and the camera shots are our own choices.
- The new tables have not run on a device; the next log decides.

### Device checklist (expected; to be confirmed on a device)
- [ ] Boot and My Page as before (the startup tables load)
- [ ] Battle: hit and death animations; a killed unit leaves; the stage finish and result screens
      appear
- [ ] Skill buttons show names and texts; a normal skill and a special skill can be used
- [ ] Glossary shows terms; the team rank letter appears on the formation screen

## Build 12 — real attacks, working turns and damage, team member changes (branch `wip/b12`)

### What the Build 11 device log showed
- The My Page leader was in frame, and leader changes stuck.
- Changing a team member made the team vanish (`team/statue_select` had no route).
- The tutorial battle loaded with units placed. But no animations played, every hit did 1 damage,
  turns never ended, and the stage had no description or rewards.

### What changed
- **Team:** `team/statue_select` puts the chosen statue in the seat. A team member swaps seats,
  a side seat can be emptied but the leader seat never can, and both battle types follow.
- **My Page:** the leader is 12% closer, at (72, -113, 322) cm, as the owner asked.
- **Battle** (docs/research/11 §3):
  - the damage spread is now sent in the client's 1/10000 unit (we had sent percent, so every
    hit did 1 damage);
  - attacks wait 100, a unit change 50 and cancel 0, so turns rotate;
  - story enemies use the attack-only AI `zako01_cmn`;
  - every statue attacks with an action set of its own model: `SKILL_<psid3>_99` (99 means
    ATTACK) for 263 statues, `SKILL_204_01` for the 3 whose model has no ATTACK action, picked from
    the player's files, with one skill row per attack id (64);
  - the stage window lists the stage's gold, and tactical chapters show the game's own chapter text.
- Build number 12, server marker `JDR_EMBEDDED_SERVER_b012`.

### Known gaps / risks (expected)
- Damage numbers and turn waits are our own choices.
- Statues have only their basic attack: no special skills or abilities yet.
- Statues start at level 1, so later stages may be too hard.
- Tactical stages have no description label of their own in the game's text.

### Device checklist (expected; to be confirmed on a device)
- [ ] My Page leader closer; changing a team member sticks
- [ ] Battle: attack animations play, damage looks normal, enemies take turns, the battle ends
      and the result screen appears
- [ ] The stage window shows the gold reward and the chapter text

## Build 11 — team view, My Page leader, first tactical battle tables (branch `wip/b11`)

### What the Build 10 device log showed
- My Page had its background, but the leader model was off frame. The character list worked.
- Team Setup showed no 3D statues, and Unity logged step-offset warnings from the pedestal code.
- Pressing Battle on a story stage hung. `bizarre_start` answered, then `dtbattle.ReversalManager.Init`
  threw a NullReferenceException (`dtbattle_damage_param` missing), and the battle update threw on
  every frame.
- The profile card, Set as Leader, followers, blocks and trophies called routes we did not answer.

### What changed
- **Positions** (docs/research/11 §1): the client reads positions in centimetres and
  `teamScaleScalar` as a percentage. Our 1.0 made team statues 1% size, which most likely hid
  them (not yet confirmed on a device), so it is now 100. The My
  Page leader stands 3.66 m in front of the `CameraIdSet0` camera, facing it. Rows also set
  `mindFrameID` 1 and the PvP AI ids to 1.
- **Tactical battle tables** (docs/research/11 §2), new master-data content:
  - `dtbattle_damage_param`: one row of chosen tuning values, reversal off;
  - `dtbattle_damage_rank_table`;
  - `dtbattle_skill_data_table`: the client's fixed skills, our basic attack `JDR_ATK_00` and
    three categories;
  - an `area_position_pattern_table` row named in every tactical area's `formation`.
  
  Statues in teams (and enemies) carry the basic attack; statue lists and detail views do not,
  since their skill views were not traced. Tactical enemies are not bosses for now.
  The SecurityStringValue encoding is implemented. The real-data proof
  (`tools/proofs/masterdata_check.py`, run by `scripts/build.sh`) decodes it back with its own
  implementation of the client's reading; this is the same reading, re-implemented, not a second
  source.
- **Routes:** `team/leader_change`, `team/set_team` (both battle types follow; a team number outside
  1–5 is refused; edits do not rotate save backups), `user/user_info_mini`
  (the card shows the main leader), `follow/follower_list`, `follow/block_list`,
  `trophy/trophy_list`, `info/notify_list`, `gasha/gasha_list` (empty).
- Build number 11, server marker `JDR_EMBEDDED_SERVER_b011`.

### Known gaps / risks (expected)
- The battle may get further and stop at the next missing piece. Our basic attack has no
  animation id, the AI uses the client's `playerauto` default, and all damage numbers are our own
  choices. The device log will show the next failure.
- My Page and team positions come from scene measurements, not the original values, so some very
  tall or very small models may sit oddly.

### Device checklist (expected; to be confirmed on a device)
- [ ] My Page: the leader is in frame
- [ ] Team Setup shows the three statues; Set as Leader sticks after leaving and returning
- [ ] Profile card opens
- [ ] Story → a stage → Battle: how far it gets (field shown? units placed? Attack button? a hit?)

## Build 10 — characters, teams, story quests from the wikis (branch `wip/b10`)

### What the Build 09 device log showed
Redrawn English art on screen; the My Page background was black (no team: the background and the
leader model come from the tactical main team's leader and its `statue_setting_table` row).

### What changed
- **Collection:** the player owns every obtainable statue (266: model, animations, action set and
  leader ability present in the player's files) at level 1, and 5 teams per battle type; the
  tactical main team (Jonathan, Jotaro, Josuke) is sent with login and team_info, which should give
  My Page its background (`bg_00NN` by JoJo part) and the leader model. Routes: `statue/statue_list`,
  `statue/statue_info`, `team/team_info`.
- **Statue numbers from the wikis:** rarity, type and Lv99 stats for 140 of 266 statues (129 from
  Gamerch matched by leader- or assist-ability name against the game's labels, 11 from ShoutWiki by
  elimination); Lv1 from the wiki for 35 of them, Lv99 / 10 for the rest; stats per level are linear
  Lv1→Lv99. Two wiki records were rejected (a typo and a rarity-order conflict). The rest, mostly
  released after the 2018 snapshot, use marked defaults.
- **Minds:** the player owns the 417 minds matched to game ids by name on Gamerch (rarity, flat
  stats; cost is a default for most); routes `mind/mind_list`, `mind/mind_info`.
- **Generated master tables:** `statue_setting_table` (266 rows), `statue_level_table` (266 × 99
  levels), `rank_table` (ranks 1–99 from Gamerch).
- **Story quests:** story button, 82 chapters (29 action, 53 tactical) and 370 stages from the
  player's files; 86 stages carry Gamerch numbers (AP, rank EXP, gold where shown, recommended level),
  matched by chapter title; the rest have defaults kept inside the game's limits (stamina ≤ 20,
  level ≤ 99). Battles are described with the player's area scenes and a wave of enemy statues;
  a clear is recorded and grants gold, rank EXP and statue EXP to the team that fought, once per
  started battle; rank-ups and AP max follow the Gamerch rank table.
- **Saves:** every change goes through one locked read-change-write; bookkeeping (login time, play
  counts) no longer rotates the 5 backups. Routes: `bizarre_list`,
  `stage_list`, `bizarre_start`, `bizarre_end`, `bizarre_continue`, `destruction`,
  `check_timed_chapter`, `support/support_user_s`, `clan/recommend`.
- **Wiki fetch:** ShoutWiki (351 pages), JoJoWiki (86 pages), Gamerch via the Wayback Machine (178
  archived data pages of 1,004; most were never archived). Raw pages stay local; only numbers with
  their source pages are committed (`docs/CONTENT.md`, `CREDITS.md`).
- Build number 10, server marker `JDR_EMBEDDED_SERVER_b010`.

### Known gaps / risks (expected)
- Battles have never run offline and probably fail somewhere: statues carry no skills, abilities or
  level-up table and the battle master tables are empty; enemy spawn naming (`WAVE_A`/`01`) is a
  guess; tactical battles send no formation or AI id (the position-pattern and AI tables are not
  generated), so tactical stages are the least likely to load. The result code for a win (0) is
  medium confidence. The stage list should show; whether start/end work needs the device log.
- Enemies use the wiki's recommended level, and the player's statues start at level 1 and only grow
  from clears, so later action chapters may be too hard.
- Enemy line-ups and rewards are defaults (the wiki shows them as images); stages after chapter 23
  and the tactical chapters have default numbers.
- Skills and abilities are not filled yet (statue details show none).

### Device checklist — expected; to be confirmed on a device
- [ ] My Page shows a background and the leader model (Jonathan)
- [ ] Team/Enhance and the statue list show the roster with names, rarity, levels, stats
- [ ] Quests → Story shows chapters and stages; starting a stage loads (or note where it stops)

## Build 09 — redrawn UI art (branch `wip/b09`)

### What came in
The owner's redrawn art pack: 464 sprites (all in English lettering) from 41 UI bundles and 4
title/boot screen files in the APK, at the exported sizes; terms Summon, Enhance,
Courage/Wisdom/Spirit/Unity/Solitude.

### What changed
- **Art import.** `jdr-patch … --art <pack.zip> --data <files>`: title/boot screens repainted in
  the APK (13 sprites, 4 files); menu art (451 sprites) stored in the APK (`assets/jdr/art.bin`,
  ~19 MB) and applied by the server on the phone while it rebuilds the English bundles (same
  originals, cache and single download). Atlases with replaced sprites are stored as RGBA32.
- `jdr_unity::texture`: ETC1/ETC2_RGBA8/RGB24/RGBA32/ARGB32/Alpha8 decode, PNG decode, paste.
- The bundle rebuild runs on up to 4 threads (desktop: ~1.1–1.5 s for all 60 bundles with art).
- Text terms aligned with the art (Gacha → Summon, Power Up → Enhance, Bravery/Intellect/
  Tenacity/Maverick → Courage/Wisdom/Spirit/Solitude).
- Server log: `[art] art pack loaded: N image(s)` and `[art] … sprite(s) replaced in this rebuild`.
- **Two reviews** (correctness; behaviour/risk). Fixed: sprite boxes now computed exactly as the
  exporter cut them (ties-to-even edges; three sprites would otherwise have been off by a pixel),
  the exporter's naming rule for repeated names, art generator version in the cache key, sprites
  with a separate alpha texture or rotation refused instead of drawn wrong, a bad image skips only
  itself (the bundle keeps its English), the patcher checks the whole pack against the player's
  bundles before building, title-screen layouts borrowed only from types with the same hash,
  macOS zip debris ignored, 2 rebuild workers when art is present, text fixes after the term
  switch, CONTRIBUTING: no game data in releases/issues/PRs.
- Build number 9, server marker `JDR_EMBEDDED_SERVER_b009`.

### Verified off-device
- Real data: all 451 menu sprites matched and replaced, 0 unmatched; UnityPy confirms every
  replaced sprite equals its PNG exactly and, in the textures whose originals are unencrypted, every
  other pixel equals the original (so the ETC decoder and the paste change nothing else).
- Real patch with the pack: 13 sprites in the 4 in-APK screen files equal their PNGs
  (`tools/proofs/art_check.py --apk`, run by build.sh).
- Removing the pack reverts: bundles with text go back to the text-only files, art-only bundles to
  their originals (real-data test).

### Known gaps / risks (expected)
- Animated lettering made of several sprites (e.g. SUCCESS!!, RETIRED, RATE UP!) may need spacing
  or timing adjustments (owner's notes); nine tutorial screens are not redrawn yet.
- RGBA32 atlases use 4x the memory of ETC2 (8x of ETC1) ones while those screens are open; check
  with `adb shell dumpsys meminfo com.bandainamcoent.jojodr` on the busiest menus.
- Storage on the phone (measured on the owner's files): originals kept 111 MiB, served English/art
  files 182 MiB (the game's own copies of those are replaced by the downloaded ones), plus the
  19 MB pack in the APK.

### Device result (Galaxy S22, Android 16) — from the owner's log and screenshots
- [x] `[art] art pack loaded: 451 image(s)`; `[l10n] 60 English file(s) ready in 1322 ms, 60 already
      on the phone` (cached after the first boot's download).
- [x] My Page buttons, header and side menu show the redrawn English art (Inbox, Notices, Missions,
      Friends, Home, Team/Enhance, Quests, My Town, Summon, Shop, Menu); Options screen in English.
- [ ] My Page 3D background is black: expected without a team (no leader statue, no
      `statue_setting_table` row) — next build.
- Town "Pick Up" dialog body still Japanese (description text tables, next batches); one route
  unknown: `clan/recommend` (now handled).

## Build 08 — English names (branch `wip/b08`)

### What the Build 07 device result showed
The download prompt appeared on the first boot; menu text labels show the English. Labels drawn
into images stay Japanese (the owner is redrawing them).

### What changed
- **Second English batch (names): 31,039 rows** from 7,690 unique strings: statue/character, event
  character and place names; skill, ability, buff and tarot names; Mind and item names, rewards and
  event shop items; chapter, stage, quest, tutorial and title names. With Build 07's batch, 33,336
  of the 50,845 text strings are English (0 stale), plus all 236 ClientMes messages.
- Names follow one name list (709 entries: characters, Stands, places, titles), so every batch
  spells them the same way.
- `jdr-tool l10n import --expand-with`: one translation per unique Japanese string, applied to
  every row with that source. New translation file `text_content.json`.
- Server log: `[l10n] … N already on the phone` (how many English files the client holds).
- Build number 8, server marker `JDR_EMBEDDED_SERVER_b008`.
- **Reviews:** code (nothing serious; `--expand-with` now checks the repo's files, not the compiled-in
  copy) and translation quality ("good": glossary followed, no placeholder or line-break errors).
  Fixed from the quality review: item names unified across tables, Hamon (not Ripple) throughout,
  Mind/skill titles reused in shop and reward tables synced to one English, the team screen's type
  labels (Bravery/Intellect/Tenacity/Maverick), a stray space in tarot effects, two mistranslations.

### Verified off-device
- Real data with the shipped translations: 32 English files, 33,336 strings replaced, 0 stale.

### Device checklist — expected; to be confirmed on a device
- [ ] Download prompt once (text.jp changed); names, skills, items, chapters show English
- [ ] `[l10n] 32 English file(s) ready …`, then on the next boot `32 already on the phone`

## Build 07 — English menus, UI art export (branch `wip/b07`)

### What the Build 06 device log showed
MyPage reached; five menu routes fell back to the unknown-route answer (present box, follow list,
items, shop, quest select).

### What changed
- **English in place** (docs/LOCALIZATION.md). The server rebuilds `text.jp` and the UI prefab
  bundles with English from `server/content/l10n/en/`, keeps the originals, and lists the English
  files in the manifest with their md5/size. The client downloads them once through its own update
  path (expect a download prompt on the first boot, about 100 MB). Replaced UI labels get "best fit"
  so longer English shrinks into its box. Log line: `[l10n] N English file(s) ready …`.
- **English boot/download/error messages**: new patch `english-clientmes` rewrites the in-APK
  ClientMes table (fingerprinted, `--disable english-clientmes`).
- **First English batch** (2,533 strings): all ClientMes messages (236), all UI prefab labels
  (1,210), and the menu text tables (1,087: My Page, options, title, team, training, evolution,
  filters/sorting, battle UI, quest types/results, arena, shop, gacha, special actions, …).
  Statue/skill/item names and descriptions, missions and events (~48,500 strings) follow in later
  batches; story scripts later still. The in-game terms text is replaced by a short "unofficial
  offline build" notice rather than translated.
- **Translator tools:** `jdr-tool l10n export` (every string of the player's copy into a local TSV)
  and `jdr-tool l10n import` (refuses lost placeholders, wrong hashes, Japanese in the English).
- **jdr-unity:** whole SerializedFile parse/write (layout and data offset preserved), generic
  type-tree decode/encode, Unity's common string table, LZ4 bundle writer.
- **Importer:** never overwrites the game's own `vcs.bytes` or our English files with a staging copy
  (otherwise a staging folder left in place would undo them at every boot).
- **Menu routes:** `get_bizarre_select`, `present_list`, `follow_list`, `item_list`, `shop_list` answer
  with a well-formed empty state.
- **UI art export** (`tools/ui-assets/export_ui.py`): every menu texture/atlas and cut-out sprite from
  the player's own copy, with a manifest for re-import (re-import comes later). Sent to the owner.
- Build number 7, server marker `JDR_EMBEDDED_SERVER_b007`.
- **Two reviews** (correctness; behaviour/risk). Both found the same serious bug, now fixed: after a
  translation update, the English file still on the phone could have been saved as the
  "original", losing the Japanese copy. Also fixed: cached English files kept their encryption
  flag; a bundle that loses its last translation is reverted; a failed state save offers no English
  that boot (instead of risking originals); a half-written or English file never replaces a kept
  original; `/cdn` serves from the last build instead of rebuilding mid-download; importer keep
  rules only while files are really ours; ClientMes post-check now counts the English rows;
  translator import requires the Japanese column and a well-formed hash; corrupt array counts are
  refused; the UI export manifest no longer pairs plain and obfuscated names; term fixes.

### Verified off-device
- Real data: all 287 serialized files / 137,728 objects of the UI bundles and text.jp decode through
  their type trees and encode back byte-identically; the files re-serialize identically.
- Real data: rebuilding every target with a placeholder for **every** string (50,845) replaces all of
  them; the rebuilt bundles hold no Japanese, parse with UnityPy (exact byte consumption), and a
  second run reuses the cache with identical md5s. Desktop: ~3 s first build, ~0.5 s cached.
- With the real translations: 32 English files, 2,297 strings replaced, 0 stale (+ 236 ClientMes in
  the APK); the real ClientMes rewrites byte-identically when nothing changes.

### Known gaps / risks (expected)
- First boot after installing builds the English files on the phone (desktop: ~2–3 s; the phone is
  slower) while the client waits for the manifest.
- Extra storage: originals + English copies (~220 MB).
- Best fit could make some labels small; layouts are untested on device.
- Text in UI images stays Japanese until the redrawn art is imported.

### Device result (Galaxy S22, Android 16) — from the owner's log (a later boot of Build 07)
- [x] `[l10n] 32 English file(s) ready in 1145 ms (0 rebuilt now …)`: the English files built on an
      earlier boot were reused from the cache (phone: ~1.1 s cached).
- [x] Boot to My Page as before; `unknown_routes=0`: the five menu routes now have handlers.
- [x] Import with the staging folder still present: `13480 already fine, 0 copied` (nothing undone).
- [x] First boot after installing showed the download prompt (owner); the English files were
      downloaded then, and later boots reuse them.
- [x] Text labels in the menus show the English (owner: "the ones that are text were translated
      fine"). Labels drawn into icons/images stay Japanese until the redrawn art is imported.

## Build 06 — master tables generated on the phone (branch `wip/b06`)

### What the Build 05 device logs showed (Galaxy S22, Android 16)
- Boot reached `getfiledata` for `in_memory_master_data` and stopped on `[cdn] … 404`: the bundle
  the dead server used to send with the game's master tables. No player copy has it (it was only
  ever held in memory).
- During an import, the client looped title → login until `vcs.bytes` arrived.

### What changed
- **`in_memory_master_data` is generated** by the server (embedded and standalone), next to the
  manifest, and listed in it with the md5 and size of exactly what `/cdn` serves (plain UnityFS,
  `isEncrypt=false`). Log line: `[assets] versionfile built: … in_memory_master_data: N tables (…)`.
- **Schema** (`server/content/masterdata/schema.json`): the 17 core assets and the serialized fields
  of the 57 types they reach, from our analysis of the client (docs/research/09-master-data.md);
  only what our content needs (code identifiers, no values or text). The bundle holds about 45
  assets, not 18: 27 more battle tables are read from the same bundle; their layouts are mapped in
  the research and join the schema with their content. Their boot readers null-check (checked in
  the code for the two read earliest).
- **Content:** `tutorial_flag_table` with the 34 flag labels the client queries (ids 0..33, no
  tutorial script downloads), so, with `get_tutorial_step` answering all ones, every tutorial and hint
  counts as done and the daily/event quest categories unlock. The other 16 core tables are written
  empty (each loader accepts an empty list); battle tables are left out until they have content.
- `jdr_unity::managed` (type trees + binary layout in the engine's own node shapes) and
  `jdr_unity::objects` (AssetBundle/MonoScript, shared with the manifest; manifest bytes unchanged).
- Import: leftovers of an interrupted import are removed; `/client/getkey` waits (≤ 12 s) while an
  import runs, so the game holds on the title instead of looping (the flag clears even if the import
  panics).
- Content files must carry well-formed sources (`jdr-research` + doc, `jdr-default` + note, outside
  sources + page + access date); CONTRIBUTING and CREDITS updated.
- `jdr-server --tutorial play` now warns: there are no tutorial scripts in the tables yet.
- If the master tables ever fail to build, the manifest is still built and served (without them),
  and the error is logged.
- Two reviews (correctness; behaviour/risk). The correctness review compared our type trees with real
  engine trees from the player's files (MonoBehaviour header, nested-class lists, strings, bools,
  Vector3, vectors: exact match) and found nothing serious. Fixed: preload order now object → script
  as the engine writes it; informational 0x8000 no longer set for lists of fixed-size structs;
  `List<bool>` refused until its packing is needed; duplicate content files refused; the import
  flag is set before the first request can arrive; the UnityPy check now compares every field
  (defaults included) with the content.
- Build number 6, server marker `JDR_EMBEDDED_SERVER_b006`.

### Verified off-device
- Real data, through the server context as on the phone: the manifest lists the master-data
  bundle with the md5 and size of exactly the bytes `/cdn` serves.
- Unit tests: the tutorial-table type tree equals the research template node for node; binary layout
  (string/bool alignment, lists); every class in the schema resolves and serializes; content rules
  (sources required, typos refused, enum names); deterministic bundle.
- Real data (`JDR_DATA`/`JDR_KEYS`): bundle built with the player's own MonoScript/AssetBundle type
  entries; `tools/proofs/masterdata_check.py` (UnityPy) reads all 17 tables at the client's container
  paths, each consuming exactly its bytes, and every tutorial row equals the content file.

### Known gaps / risks (expected)
- Whether the engine reads our objects through the shipped type trees (script hash differs from the
  build's) is expected from Unity's behaviour and from the manifest working, but is **first tested on
  the device** in this build.
- No team yet, so MyPage shows no leader model. Glossary empty. Battles, gacha scenes and special-move
  cameras need real rows (M4 content) and the battle tables.
- `rank_table` exists but is empty: player-rank lookups return a zero row (battle-result exp bar).

### Device result (Galaxy S22, Android 16) — confirmed by device log
- [x] `versionfile built: 13480 entries, 1845 KiB; in_memory_master_data: 17 tables
      (tutorial_flag_table 34 rows), 32 KiB; 1061 ms` (in the background, before the title).
- [x] `[cdn] GET /cdn/0a59….bytes 200 out=33596B (generated in_memory_master_data)`: the client
      accepted the generated tables (our MonoScripts and type trees) and left TitleLoad.
- [x] **MyPage reached** (owner: "We got to the menu"): `product_list`, `banner_list`, `user_info`,
      `team_info`, `check_forced_notify`, `event_list`, `bizarre_resumption`, `get_loginbonus`,
      `get_menu_notify`, then menu navigation (present box, follow list, items, shop).
- [x] No tutorial ran (the 34-flag table + all-ones `get_tutorial_step` work as intended).
- Unknown routes hit (answered with an empty OK): `bizarre/get_bizarre_select`,
  `present/present_list`, `follow/follow_list`, `item/item_list`, `shop/shop_list`. Next build adds
  proper handlers.
- Import re-run was a no-op (13,480 already fine, 10 s); the staging folder can be deleted.

## Build 05 — keep the game files, import them, review fixes (branch `wip/b05`)

### What the Build 04 device logs showed (Galaxy S22, Android 16)
- The account persisted across the update (login with the saved uuid, `existStatus 0`).
- `vcs.bytes` was missing: the game had **deleted its whole download folder**. Cause, from the
  client code: `ResourceDownloadUIController.StartLoad` runs a one-time "cache clear of non-encrypted
  files" (`DoCacheClearProcess` → `IOManager.DeleteAllInDirectory(persistentDataPath)`) whenever the
  PlayerPrefs flag behind `SaveDataManager.LoadNonObfuscatedClearFlag` is unset, which it is after a
  reinstall. Our server never writes there.
- After the owner pushed the files back with adb: `vcs.bytes: Permission denied`; the files belong to
  the shell user, the game falls back to the title and logs in again in a loop.

### What changed
- **`keep-files` patch** (libil2cpp @0xfd1534, fingerprinted): `LoadNonObfuscatedClearFlag` returns
  true, so the wipe never runs. `tools/proofs/keep_files_check.py` confirms on the player's binary
  that the cache clear is its only caller.
- **File importer** in the embedded host: copies `/data/local/tmp/jdr-import/files` into the game's
  `files/` as the app (replacing unreadable shell-owned copies, `vcs.bytes` last, temp file +
  rename, source untouched), then the manifest is built. Expected to work (apps may read
  world-readable files there); to be confirmed on a device.
- Boot diagnostics: `[assets] game files: N file(s), …` (vcs.bytes present? recorded files missing?).
- Manifest build outside the lock, failures cached for 30 s, poison-safe, template scan capped.
- **Review fixes (Builds 03–04):** `unity-heap` now uses 16 MiB pools (shorter pool/large lists in
  busy heaps; the proof allows exactly that one field to differ and also checks the calling
  convention, the callers and the storage size); bundle reader caps block/node counts and sizes;
  type-tree flags match Unity's (0x8000 on variable-size nodes); UnityPy check script for the
  manifest; `build.sh` lists skipped checks and requires the proofs when `JDR_APK` is set.
- Docs: restore step via the staging folder, missing-files and permission troubleshooting,
  `--disable unity-heap`, log redaction; CREDITS links.
- Build number 5, server marker `JDR_EMBEDDED_SERVER_b005`.

### Device result (Galaxy S22, Android 16) — confirmed by device logs
- [x] Import from `/data/local/tmp/jdr-import/files` works (apps may read it): first run copied
      11,000 files / 1.2 GB in ~20 s before the game was closed; the next run resumed and finished in
      13 s (2,380 copied, 2,378 unreadable shell-owned copies replaced, 0 failed).
- [x] `[assets] game files: 13480 file(s), all 13479 recorded files present`;
      `versionfile built: 13479 entries, 1845 KiB, 3544 ms` (background, before the title).
- [x] The client accepted the generated manifest: `[cdn] … 200 … (generated versionfile)`, **no other
      downloads** (every local file judged up to date), no errors.
- [x] Then `get_system_config`, `get_tutorial_step`, and `getfiledata` for `in_memory_master_data`
      → 404: the expected M1.5 stop.
- [ ] After a reinstall or "Clear storage", the files are no longer wiped (not tested yet).
- Note: during an import the client loops title → login until `vcs.bytes` arrives (it is copied
  last). Next build: hold `/client/getkey` until the import finishes; clean leftover temp files.

## Build 04 — generated asset manifest (branch `wip/b04`)

### What changed
- **`server/unity` (new, shared):** UnityFS read (LZ4/LZ4HC) and write (uncompressed),
  SerializedFile v17 type-table parse and write, type trees for our MonoBehaviour classes.
- **`versionfile` generated by the server** from the game's own `files/` folder (read-only): one
  entry per file recorded in `vcs.bytes` (path = decoded name + `.bytes`, obfuscated name, the md5 the
  game recorded, real size, encrypted flag from the JJEC header). Engine type definitions
  (MonoScript, AssetBundle) are lifted at runtime from one of the player's bundles and must match
  their fingerprints. Cached until `vcs.bytes` changes; the embedded host builds it in the
  background at boot. Served when `getfiledata` asks for the manifest's obfuscated name.
- Settings split: `files_dir` (CDN import folder) vs `game_files_dir` (manifest source).
- Content policy: wiki-sourced values committed with sources, credited in `CREDITS.md`.
- Build number 4, server marker `JDR_EMBEDDED_SERVER_b004`.

### Verified off-device
- Real data: 13,479 entries (4,368 encrypted), 1.89 MB bundle, built in ~0.1 s on a PC.
- UnityPy (an independent Unity reader) parses the bundle (`tools/proofs/versionfile_check.py`, run
  by `build.sh` with `JDR_DATA` + `JDR_KEYS`): container
  `assets/resources/version/android/versionfile.asset`, MonoScript
  `ScSystem.ScIO.AssetBundleVersionInfo` / `Assembly-CSharp.dll`, every entry decodes through our
  type tree.
- End to end on the standalone server: `getfiledata` returns the URL for the manifest's obfuscated
  name, and that URL serves the generated bundle (cached on repeat).

### Known gaps / risks (expected)
- `in_memory_master_data` is not built yet: the game is expected to stop at that request (M1.5,
  Build 05).
- Our `AssetBundleVersionInfo` type carries its own script hash, so the engine must read it through
  the type tree (the standard path for bundles with type trees). To be confirmed on a device.

### Device checklist — expected; to be confirmed on a device
- [ ] `[assets] versionfile built: … entries` in the `JDR` log soon after boot
- [ ] `[cdn] GET /cdn/<manifest>.bytes 200 … (generated versionfile)`
- [ ] no re-download of game files (no other `/cdn/` requests for existing files)
- [ ] next requests: get_system_config / get_tutorial_step and/or the master-data bundle (expected stop)

## Build 03 — Unity allocator crash fix (branch `wip/b03`)

### What the Build 02 device log showed (Galaxy S22, Android 16)
- **The embedded server works on the device:** `jdr embedded build 2` (+5 ms), `keys loaded`
  (+19 ms), `listening on 127.0.0.1:18080`; then `POST /common/get_version 200` twice and
  `POST /api/user/login 200` (new user, `existStatus 4`).
- 26 ms after the login reply the game crashed in `libunity.so` (SIGSEGV, fault addr 0x106645) inside
  `JsonUtility.FromJson`, right after Unity's own error **"Using memoryadresses from more that 16GB
  of memory"**. Growthbeat (analytics) failed offline and caught its own exception (not the cause).

### Cause
Unity 2018.4.1's `UnityDefaultAllocator` (ALLOC_DEFAULT, ALLOC_GAMEOBJECT, ALLOC_GFX) records every
malloc'd block in a page table with 5 slots of 4 GiB address windows. Android 11+'s Scudo allocator
spreads memory over more windows; the slot search returns -1 and the next access faults (crash
frames 0x9ffdb4 / 0x9ff968 are exactly that code). This is an engine bug on new Android, not a
server-data problem; Unity fixed it in a later 2018.4 release. The `-systemallocator` switch does
not help: in this release build its result is ignored.

### What changed
- **`unity-heap` patch** (evidence: the boot crash is gone on the device; long sessions, memory use
  and frame pacing with the new allocators are not yet observed): replaces the 96-byte body of the `UnityDefaultAllocator` constructor
  (libunity @0x9ff824, fingerprinted by library and window SHA-256) with code that builds a
  `DynamicHeapAllocator`, field for field like the engine's own inline `ALLOC_FALLBACK` heap. The
  proof script checks on the real binary that only the three allocators above call that
  constructor, that the page-table code is reachable only from its own class, and that each object
  has 0x140 bytes of storage (the constructor writes below 0x118). The new heaps lock (like the
  fallback heap) and use 1 MiB pools.
- **Equivalence proof on the real binary** (`tools/proofs/unity_heap_equiv.py`; `build.sh` runs it
  and requires it whenever `JDR_APK` is set):
  arm64 emulation of the patched constructor vs the engine's inline construction on a poisoned
  object → 129 bytes written, **0 bytes differ**, same mutex-init call.
- Build number 3, server marker `JDR_EMBEDDED_SERVER_b003`.

### Device result (Galaxy S22, Android 16) — confirmed by device log
- [x] no "Using memoryadresses from more that 16GB" line, no SIGSEGV after login (fix confirmed)
- [x] terms page served (`GET /web/information/terms_a.html 200`), Accept → `get_nonce` →
      `[account] created user_id=100000001` → second login with the new uuid
- [x] `/api/client/getkey 200`, then `getfiledata` for **one** file: `versionfile` (decoded name) →
      `GET /cdn/<obfuscated>.bytes 404` → the expected stall (M1.5 builds `versionfile`)
- [ ] `get_system_config` / `get_tutorial_step` not seen yet (they come after the manifest)
- Notes: Growthbeat throws offline and catches it itself (harmless; debloat in M6). The process
  ended with SIG 9 (app closed), not a crash.

## Build 02 — embedded server (branch `wip/b02`)

### What changed
- **`libjdr.so`** (`hosts/embedded`, aarch64, NDK r28c API 21, 16 KiB pages): the same server as
  `jdr-server`, inside the game process. A constructor only spawns a thread (the game never waits);
  that thread finds the app's own APK from where `libjdr.so` is mapped, reads the player's keys from
  the stored asset `assets/jdr/keys.json`, and serves on 127.0.0.1:18080 (retries forever if the port
  is taken, FATAL line once a minute). State in `/data/user/<n>/<pkg>/jdr/` (adoptable-storage
  fallback); logs and save backups copied to `/sdcard/Android/data/<pkg>/jdr/{logs,saves}/`
  (changed files only, logs pruned); every log line mirrored to logcat, tag `JDR`.
- **`embed-server` patch:** adds `lib/arm64-v8a/libjdr.so` (validated: aarch64, 16 KiB, build
  marker `JDR_EMBEDDED_SERVER_b002` shown in the report), embeds the keys asset, and renames
  `libmain.so`'s `liblog.so` dependency to `libjdr.so` (same length, in place; libmain imports no
  liblog symbols, and libjdr depends on liblog itself). Fingerprinted on the libmain SHA-256; the ELF
  editor proves the string is unshared (dynamic tags, verneed/verdef, all symbols via DT_HASH,
  tail-merged strings) and returns errors on malformed input.
- `--port` is refused with the in-game server; `--disable embed-server` builds the PC dev-loop APK.
- Server limits: 2 MiB bodies, 32 connections, 20 s read/write timeouts.
- `build.sh` builds `libjdr.so` when `ANDROID_NDK` is set and only embeds a library built in the
  same run.
- Docs: PLAYER-SETUP rewritten for the in-game server (inline steps, success checklist, recovery
  without uninstall, save/key warnings), SECURITY in-game section, DEV-LOOP `adb reverse --remove-all`.
- Two independent reviews (correctness inside the game process; behaviour/risk): all findings fixed.

### Tests
| Suite | Result |
|---|---|
| core | 16 passed |
| crypto (+ real data with `JDR_DATA`) | 14 + 1 passed |
| embedded (zip reader, own-APK detection with foreign APKs mapped, boots from an APK asset and answers get_version, log pruning, marker) | 7 passed |
| patcher (incl. ELF NEEDED swap and its refusals) | 15 passed |
| services | 9 passed |
| end-to-end boot sequence | 5 passed |
| real patch with the embedded server (`JDR_APK`, `JDR_KEYS`, `ANDROID_NDK`) | all post-checks ok |

Verified off-device: `libjdr.so` has one constructor in `.init_array` (relocated to `jdr_init`),
BIND_NOW, 16 KiB LOAD alignment; patched `libmain.so` NEEDED = libjdr, libstdc++, libm, libdl, libc;
the keys asset reads back from the signed APK (after the APK Signing Block) identically to `zipfile`.

### Known gaps (expected)
- Same stall point as Build 01: `versionfile` and `in_memory_master_data` (M1.5).
- The "game keeps working if our module fails" latch covers Rust panics only; if `libjdr.so` cannot
  load, the game cannot start (recovery documented, no uninstall needed).

### Device checklist (Galaxy S22, Android 16) — expected; to be confirmed on a device
Follow docs/PLAYER-SETUP.md. Send `local/logcat.txt` and `adb pull …/jdr/logs`.
- [ ] patched APK installs; the game launches (does not close immediately)
- [ ] logcat `JDR`: `jdr embedded build 2`, `keys loaded`, `listening on 127.0.0.1:18080`
- [ ] `[api] POST /common/get_version 200` at the title screen
- [ ] terms page → `[account] created` → second login
- [ ] getkey / get_system_config / get_tutorial_step / getfiledata, then the expected stall
- [ ] `/sdcard/Android/data/com.bandainamcoent.jojodr/jdr/logs/` and `…/saves/` appear
- [ ] restart the game: same account (`existStatus 0`), no FATAL bind line

## Build 01 — dev loop groundwork (branch `wip/b01`)

### What changed
- **Research (M0):** docs/research/01–08, docs/PROTOCOL.md (171 request classes → paths),
  docs/protocol/{envelope,boot,assets}.md. Decision on §2.2: Rust server, arm64 only, redirect by
  rewriting one metadata string literal + allowing cleartext HTTP; the server then hands out its own
  API/web bases.
- **Key recovery** (`jdr-tool keys`): asset key + IV recovered from the player's own files (frequency
  attack on obfuscated names, IV from the fixed UnityFS header), envelope key read from the player's
  own APK (fingerprinted), sound key supplied by the player. Checks the copy is complete against the
  game's own `vcs.bytes` record. Keys go to a git-ignored `local/keys.json`.
- **Patcher v0** (`jdr-patch`): `server-url` (metadata literal #4137 → `http://127.0.0.1:18080`),
  `cleartext` (`android:usesCleartextTraffic="true"` via a binary-manifest editor), `drop-armv7`.
  Build fingerprinted on metadata, libil2cpp and manifest SHA-256. zipalign (16 KiB pages for .so),
  apksigner v1+v2+v3, signing-key pin, input/output guards, patch report with post-checks.
- **Server v0** (`jdr-server`, standalone): std-only HTTP/1.1 server on 127.0.0.1, envelope codec,
  local accounts (schema-versioned, backups, unreadable save ≠ new user), the new-player boot chain
  (get_version, login, get_nonce, create_user, getkey, get_system_config, get_tutorial_step,
  tutorial, getfiledata, product_list, user_info, update_username, team_info, check_forced_notify,
  event_list, banner_list, get_loginbonus, get_menu_notify, bizarre_resumption), terms page, CDN from
  the player's files, per-request log lines, `[status]` line, secret-field redaction, loopback-Host
  check. Unknown routes answer OK and are logged as `UNKNOWN ROUTE`.
- Two independent reviews (correctness; behaviour/risk): all findings fixed except the content
  question below.

### Tests
| Suite | Result |
|---|---|
| core (http, envelope, clock, storage) | 16 passed |
| crypto (aes, names, containers, key recovery) | 14 passed |
| crypto real-data (`JDR_DATA`): key recovery, all 4,368 encrypted bundles decrypt, vcs md5/size valid | 1 passed |
| patcher (metadata, AXML, zip, signing parsers, patches) | 12 passed |
| services (accounts, CDN, redaction, host check, URLs) | 9 passed |
| end-to-end over a socket (boot sequence in client order) | 5 passed |
| real patch of the 3.12.0 APK (`JDR_APK`) | all post-checks ok; `aapt2` parses the manifest |
| `cargo check --target aarch64-linux-android` (shared code) | ok |

### Known gaps (expected)
- `versionfile` and `in_memory_master_data` do not exist in any player copy (they were only ever
  held in memory). Until M1.5 rebuilds them, **TitleLoad is expected to stall** after getkey /
  get_system_config / get_tutorial_step / getfiledata.
- Tutorial is skipped by default (`--tutorial play` exists, but the tutorial needs master data).
- Sound key unverified (public list entry); a wrong key means silent downloaded audio.
- No team/statues yet: MyPage would show no leader model.

### Device checklist (Galaxy S22, Android 16) — expected; to be confirmed on a device
Follow docs/DEV-LOOP.md. Please send the newest `local/server/logs/server-*.log` and
`local/logcat.txt`.
- [ ] `jdr-tool keys` prints "copy is complete"
- [ ] patched APK installs (arm64), icon launches
- [ ] title screen; server log shows `POST /common/get_version 200`
- [ ] tap start → terms page appears with an Accept button (`GET /web/information/terms_a.html 200`)
- [ ] account created (`[account] created …`), second `/api/user/login` with existStatus 0
- [ ] `/api/client/getkey`, `/api/common/get_system_config`, `/api/user/get_tutorial_step` answered
- [ ] which files `getfiledata` asks for (log line `[assets] getfiledata …`) and where it stalls
- [ ] any `UNKNOWN ROUTE` lines
- [ ] logcat: exceptions after the last server request (to confirm the stall cause)

### Open
- **Content policy question (owner):** commit wiki-sourced values (stats, skill numbers) for the
  master-data rebuild as cited JSON, or keep them out of the repo.
- M1.5 design: docs/design/master-data.md (draft).
