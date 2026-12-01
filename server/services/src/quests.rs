//! Story quests: chapters, stages, battle start and end.
//!
//! Chapters, stages, area scenes and maps are identifiers from the player's own files
//! (`server/content/quests.json`, built by `tools/content/build_quests.py`); stamina, rewards and
//! enemies come from the wikis where merged, marked defaults elsewhere. The battle itself runs on
//! the client: the server describes it (areas, waves, enemies) and records the result.

use crate::collection::{self, Collection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeSet;

pub const QUESTS_JSON: &str = include_str!("../../content/quests.json");
/// Daily and event chapters (`tools/content/build_extra_quests.py`).
pub const QUESTS_EXTRA_JSON: &str = include_str!("../../content/quests_extra.json");

#[derive(Debug, Clone, Deserialize)]
pub struct StageDef {
    #[serde(rename = "stageId")]
    pub stage_id: String,
    #[serde(default)]
    pub areas: Vec<String>,
    #[serde(rename = "mapId")]
    pub map_id: String,
    #[serde(rename = "useStamina")]
    pub use_stamina: i64,
    #[serde(rename = "gainRankExp")]
    pub gain_rank_exp: i64,
    pub gold: i64,
    #[serde(rename = "enemyLevel")]
    pub enemy_level: i64,
    pub enemies: Vec<String>,
    /// The stage's three star missions from a wiki (QuestMissionClearType, action stages;
    /// `build_quests.py`); empty where no wiki lists them.
    #[serde(default)]
    pub missions: Vec<i64>,
    /// The stage's first-clear and special rewards from a wiki (`rewards` in quests.json,
    /// Builds 43-44); empty where no wiki lists them.
    #[serde(default)]
    pub rewards: StageRewards,
}

/// `rewards` of a stage in quests.json.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct StageRewards {
    #[serde(default, rename = "firstClear")]
    pub first_clear: Vec<RewardDef>,
    #[serde(default)]
    pub special: Vec<RewardDef>,
}

/// One reward as the wiki writes it: `itemId` only where the name is exactly one of the game's
/// own ITEM_<id>_NAME labels, `qty` null where the wiki gives none.
#[derive(Debug, Clone, Deserialize)]
pub struct RewardDef {
    #[serde(rename = "nameJp")]
    pub name_jp: String,
    pub qty: Option<i64>,
    #[serde(rename = "itemId")]
    pub item_id: Option<i64>,
}

/// The tactical stages' first-clear 「ダイヤ」 (atwiki; quantity 1 derived from Bahamut snA=940,
/// docs/research/10 §Build 44). No ITEM label reads ダイヤ, so the builder leaves `itemId` null;
/// a reward Diamond is the free Diamond Coins, item 10 (PayType Free counts `stoneNum +
/// stoneNumFree` as item 10, docs/research/15; the id missions and the Message Box already use).
const DIAMOND_JP: &str = "ダイヤ";
pub const DIAMOND_COIN_ITEM: i64 = 10;

/// The rewards the server can credit, as (item id, count): a wiki reward with a quantity and an
/// item id (with `diamond`, the first-clear Diamond as item 10). A reward without a resolved id
/// (the action chapter-final ダイヤモンドコイン: two labels, ITEM_0000 and ITEM_0010, read so; the
/// 103 tactical specials without an exact label) is left out.
fn creditable(list: &[RewardDef], diamond: bool) -> Vec<(i64, i64)> {
    list.iter()
        .filter_map(|r| {
            let id = r
                .item_id
                .or((diamond && r.name_jp == DIAMOND_JP).then_some(DIAMOND_COIN_ITEM))?;
            Some((id, r.qty.filter(|q| *q > 0)?))
        })
        .collect()
}

impl StageDef {
    /// The first-clear rewards (`firstRewardList`; the stage window's `rewardItemSet[0]`).
    pub fn first_clear_rewards(&self) -> Vec<(i64, i64)> {
        creditable(&self.rewards.first_clear, true)
    }

    /// The special rewards (`starRewardList`; the stage window's `reward3StarsItemSet[0]`).
    pub fn special_rewards(&self) -> Vec<(i64, i64)> {
        creditable(&self.rewards.special, false)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ChapterDef {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    pub num: i64,
    #[serde(rename = "stageType")]
    pub stage_type: i64,
    #[serde(rename = "chapterMap")]
    pub chapter_map: Option<i64>,
    /// BizarreCategoryType: 1 story, 6-12 daily (Sunday to Saturday), 13+ event.
    #[serde(default = "story_category")]
    pub category: i64,
    pub stages: Vec<StageDef>,
}

fn story_category() -> i64 {
    STORY_CATEGORY
}

/// One weekday's daily tile, or one event tile (from `quests_extra.json`).
#[derive(Debug, Clone, Deserialize)]
pub struct DailyDef {
    pub category: i64,
    pub banner: String,
}

/// An event with a tile (docs/research/25-events-raids.md). `kind`: "exchange", "point",
/// "high_score", "high_score_shop" or "quiz"; `currency` the item its quests drop (0 = none).
#[derive(Debug, Clone, Deserialize)]
pub struct EventDef {
    #[serde(rename = "eventId")]
    pub event_id: String,
    pub category: i64,
    pub banner: String,
    #[serde(default = "exchange_kind")]
    pub kind: String,
    #[serde(default)]
    pub currency: i64,
    /// Event bonus units (ours): statues in the team and Minds on it raise the event's drops.
    #[serde(default, rename = "bonusStatues")]
    pub bonus_statues: Vec<String>,
    #[serde(default, rename = "bonusMinds")]
    pub bonus_minds: Vec<String>,
    /// High-score stages and their scoring rule (DTEventPointType: 2 turns, 3 max damage,
    /// 4 total damage), from the stage names.
    #[serde(default)]
    pub scoring: std::collections::BTreeMap<String, Vec<i64>>,
    #[serde(default)]
    pub quiz: Vec<QuizDef>,
}

fn exchange_kind() -> String {
    "exchange".into()
}

/// A quiz chapter: the question stage, the three answer stages and the right one (from the
/// event's own answer scripts).
#[derive(Debug, Clone, Deserialize)]
pub struct QuizDef {
    #[serde(rename = "chapterId")]
    pub chapter_id: String,
    pub question: String,
    pub answers: Vec<String>,
    pub correct: String,
}

/// A campaign banner (Campaign Info): `ec_<id>_..._start` with a name label.
#[derive(Debug, Clone, Deserialize)]
pub struct CampaignDef {
    #[serde(rename = "campaignId")]
    pub campaign_id: String,
    pub banner: String,
    pub name: String,
}

/// A Labyrinth room's cost from a wiki (`quests_extra.json` `labyrinth.rooms`, Build 43,
/// docs/research/22 §2.1), by the client's room label `STAGE_DU01_<floor>_<room>`.
#[derive(Debug, Clone, Deserialize)]
pub struct LabyrinthRoomDef {
    pub label: String,
    #[serde(rename = "useMentality")]
    pub use_mentality: i64,
}

/// A Labyrinth floor reward from a wiki (`labyrinth.floorRewards`).
#[derive(Debug, Clone, Deserialize)]
pub struct LabyrinthRewardDef {
    pub floor: i64,
    #[serde(rename = "itemId")]
    pub item_id: i64,
    pub count: i64,
}

/// The wiki-sourced Labyrinth content (`build_extra_quests.py`, research-b43); everything else
/// about the Labyrinth is ours (`labyrinth.rs`).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct LabyrinthDef {
    #[serde(default)]
    pub rooms: Vec<LabyrinthRoomDef>,
    #[serde(default, rename = "floorRewards")]
    pub floor_rewards: Vec<LabyrinthRewardDef>,
}

#[derive(Deserialize)]
struct ExtraDoc {
    daily: std::collections::BTreeMap<String, DailyDef>,
    events: Vec<EventDef>,
    #[serde(default)]
    campaigns: Vec<CampaignDef>,
    chapters: Vec<ChapterDef>,
    #[serde(default)]
    labyrinth: LabyrinthDef,
}

fn extra() -> &'static ExtraDoc {
    static CELL: std::sync::OnceLock<ExtraDoc> = std::sync::OnceLock::new();
    CELL.get_or_init(|| serde_json::from_str(QUESTS_EXTRA_JSON).expect("quests_extra.json"))
}

/// The events with a tile, in order.
pub fn events() -> &'static [EventDef] {
    &extra().events
}

/// The wiki-sourced Labyrinth room costs and floor rewards.
pub fn labyrinth() -> &'static LabyrinthDef {
    &extra().labyrinth
}

/// The campaign banners, in order.
pub fn campaigns() -> &'static [CampaignDef] {
    &extra().campaigns
}

pub fn event_by_id(id: &str) -> Option<&'static EventDef> {
    events().iter().find(|e| e.event_id == id)
}

pub fn event_for_category(category: i64) -> Option<&'static EventDef> {
    events().iter().find(|e| e.category == category)
}

/// The scoring rule of a high-score stage (None for every other stage).
pub fn scoring_of(stage_id: &str) -> Option<&'static [i64]> {
    events()
        .iter()
        .find_map(|e| e.scoring.get(stage_id))
        .map(Vec::as_slice)
}

/// Today's daily tile: the game's day turns at 04:00 JST (research pack `economy.daily_reset`).
pub fn daily_today() -> Option<&'static DailyDef> {
    daily_on(jdr_core::clock::now())
}

/// The daily tile of a moment: the weekday of its game day (`missions::game_day`, 04:00 JST).
pub fn daily_on(now: i64) -> Option<&'static DailyDef> {
    const CODES: [&str; 7] = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "STA"];
    // 1970-01-01 (game day 0) was a Thursday.
    let weekday = (crate::missions::game_day(now) + 4).rem_euclid(7) as usize;
    extra().daily.get(CODES[weekday])
}

pub fn chapters() -> &'static [ChapterDef] {
    static CELL: std::sync::OnceLock<Vec<ChapterDef>> = std::sync::OnceLock::new();
    CELL.get_or_init(|| {
        #[derive(Deserialize)]
        struct Doc {
            chapters: Vec<ChapterDef>,
        }
        let mut all = serde_json::from_str::<Doc>(QUESTS_JSON)
            .map(|d| d.chapters)
            .unwrap_or_default();
        all.extend(extra().chapters.iter().cloned());
        all
    })
}

pub fn find_stage(stage_id: &str) -> Option<(&'static ChapterDef, &'static StageDef)> {
    chapters().iter().find_map(|c| {
        c.stages
            .iter()
            .find(|s| s.stage_id == stage_id)
            .map(|s| (c, s))
    })
}

/// Story progress kept in the save.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Progress {
    #[serde(default)]
    pub cleared: BTreeSet<String>,
    #[serde(default)]
    pub play_counts: std::collections::BTreeMap<String, i64>,
    /// The battle started and not yet ended: `bizarre_end` pays out only for it, once.
    #[serde(default)]
    pub pending: Option<PendingBattle>,
    /// Missions cleared per stage, from the clients' `starClearList`: DT types on tactical
    /// stages, QuestMissionClearType on action ones.
    #[serde(default)]
    pub stars: std::collections::BTreeMap<String, BTreeSet<i64>>,
    /// Mission counters and claims (Build 21).
    #[serde(default)]
    pub missions: crate::missions::MissionState,
    /// The Message Box (Build 22).
    #[serde(default)]
    pub presents: crate::presents::PresentBox,
    /// Box and Count Up summon progress (Build 22).
    #[serde(default)]
    pub gasha: crate::services::gasha::GashaState,
    /// Event points per event (point events, Build 23).
    #[serde(default)]
    pub event_points: std::collections::BTreeMap<String, i64>,
    /// Mentality and the Labyrinth run in progress (docs/research/22-labyrinth.md).
    #[serde(default)]
    pub dungeon: crate::labyrinth::DungeonState,
    /// Arena standing, team durability and opponents (docs/research/23-arena.md).
    #[serde(default)]
    pub arena: crate::services::arena::ArenaState,
    /// Best result per high-score stage (docs/research/25-events-raids.md).
    #[serde(default)]
    pub high_scores: std::collections::BTreeMap<String, crate::services::event::HighScore>,
    /// The answer stage first cleared per quiz chapter (the player's answer).
    #[serde(default)]
    pub quiz_answers: std::collections::BTreeMap<String, String>,
    /// The Town and its AI members (docs/research/24-town.md).
    #[serde(default)]
    pub town: crate::town::TownState,
    /// The build whose notes the player has opened (Notices; docs/research/27-support-and-news.md).
    #[serde(default)]
    pub notes_seen_build: u32,
}

/// The three tactical missions of a stage (docs/research/11 §3): clear the quest, every member
/// survives, clear within a number of turns. `starTarget` is the DTBattleQuestMissionClearType the
/// client checks itself when the battle ends; `comment` is the mission's text label, with
/// `{starParam}` replaced by `param`.
pub fn dt_missions(s: &StageDef) -> [(i64, String, String); 3] {
    // Turn limit: ours (jdr-default), 10 turns for the first area and 5 more for each further one.
    let turns = 10 + 5 * (s.areas.len().max(1) as i64 - 1);
    [
        (1, "DT_QM_Text_001".into(), String::new()),
        (2, "DT_QM_Text_002".into(), String::new()),
        (10, "DT_QM_Text_010".into(), turns.to_string()),
    ]
}

/// The three action-stage missions (docs/research/11 §4, 30 §6). A story stage a wiki lists
/// (Gamerch 特別報酬条件, JoJo Wiki, the Bahamut forum; `missions` in quests.json, Build 43) sends
/// the wiki's three, e.g. clear the quest (QuestMissionClearType 14 NoCondition), all team members
/// survive (7 NobodyDied), use an SP skill (22). Other action stages send all team members
/// survive (7), defeat all enemies (8 KillAllEnemy) and use a Skill (20 UseSkill): that choice is
/// design from the Diamond Records PC playtest, used with its author's permission.
/// `starTarget` is the action enum: `BattleLogManager.GetClearMissionList` 0xC05DFC checks each
/// row's type itself, with the thresholds built into the type, so `param` is not read (empty, as
/// the labels have no `{starParam}`). Labels are the game's own
/// `QuestMission_JP:QuestMissionText_<type + 2>` (texts 0-2 are counters; 3 is type 1 UseSupport,
/// 16 is type 14 NoCondition), shown through our translations.
pub fn action_missions(s: &StageDef) -> [(i64, String, String); 3] {
    let types = match s.missions[..] {
        [a, b, c] if s.missions.iter().all(|t| mission_types(0).contains(t)) => [a, b, c],
        _ => [7, 8, 20],
    };
    types.map(|t| (t, format!("QuestMissionText_{}", t + 2), String::new()))
}

/// The three mission types a stage shows (its `starList` targets).
pub fn stage_mission_types(c: &ChapterDef, s: &StageDef) -> [i64; 3] {
    let rows = if c.stage_type == 1 {
        dt_missions(s)
    } else {
        action_missions(s)
    };
    rows.map(|(t, ..)| t)
}

/// The mission types the client can report as cleared for a stage type: DT types 1..16 for
/// tactical stages, QuestMissionClearType 1..46 for action ones (0 None and 47 NoContinue fall
/// outside the action check's switch and never clear).
pub fn mission_types(stage_type: i64) -> std::ops::RangeInclusive<i64> {
    if stage_type == 1 {
        1..=16
    } else {
        1..=46
    }
}

/// Loading-screen tips with a title, a text and a picture in the player's files
/// (`TipsTitle_<nnn>`, `TipsText_<nnn>`, bundle `ui_tips_<nnn>`; docs/research/11 §4).
const TIPS: &[u16] = &[
    1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13, 14, 15, 16, 18, 19, 20, 21, 24, 25, 26, 27, 28, 29, 30,
    31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 50, 51, 52, 53, 55, 56, 57, 58,
    59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 72, 73, 74, 100,
];

/// The stage's loading tip: a stable pick by the stage id.
pub fn quest_tips(stage_id: &str) -> Value {
    let h = stage_id.bytes().fold(0x811c_9dc5u32, |h, b| {
        (h ^ b as u32).wrapping_mul(0x0100_0193)
    });
    let n = TIPS[h as usize % TIPS.len()];
    json!({
        "tipsId": n.to_string(), "tipsType": 0,
        "tipsTitleText": format!("TipsTitle_{n:03}"), "tipsText": format!("TipsText_{n:03}"),
        "tipsPicture": format!("ui_tips_{n:03}")
    })
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PendingBattle {
    pub stage_id: String,
    pub stage_type: i64,
    pub team_num: i64,
    /// The AI supporter picked for the battle (services/support.rs), if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<String>,
}

const OPEN: &str = "2020-01-01 00:00:00";
const CLOSE: &str = "2099-12-31 23:59:59";
/// BizarreCategoryType.STORY_01: the single story category we list.
pub const STORY_CATEGORY: i64 = 1;

/// `QuestInfo` for the story button.
pub fn story_quest_info() -> Value {
    json!({ "questHomeId": "ST", "category": STORY_CATEGORY, "bannerType": 1, "bannerFileName": "",
            "day": 0, "Priority": 1, "eventMasterId": "", "startDate": OPEN, "endDate": CLOSE })
}

/// The chapter title/name labels: `CHAPTER_ST_01` / `CHAPTER_NAME_ST_01` (and the DT forms).
fn name_label(c: &ChapterDef) -> String {
    c.chapter_id.replacen("CHAPTER_", "CHAPTER_NAME_", 1)
}

/// The chapter description label: the game has `ChapterText_DT_ST_<nnn>` for the tactical story
/// chapters (000 and 401-478); other chapters keep their id (shown as is).
fn summary_label(c: &ChapterDef) -> String {
    if c.stage_type == 1 && (c.num == 0 || (401..=478).contains(&c.num)) {
        format!("ChapterText_DT_ST_{:03}", c.num)
    } else {
        c.chapter_id.clone()
    }
}

pub fn chapter_info(c: &ChapterDef, p: &Progress) -> Value {
    let stages: Vec<Value> = c
        .stages
        .iter()
        .map(|s| {
            json!({ "stageId": s.stage_id, "clearFlg": p.cleared.contains(&s.stage_id) as i64,
                    "specialRewardFlg": 0, "playCount": p.play_counts.get(&s.stage_id).copied().unwrap_or(0),
                    "isRaid": 0 })
        })
        .collect();
    json!({
        "chapterId": c.chapter_id, "name": name_label(c), "category": c.category,
        "summary": summary_label(c), "chapterNum": c.num,
        "startStageId": c.stages.first().map(|s| s.stage_id.as_str()).unwrap_or(""),
        "lastStageId": c.stages.last().map(|s| s.stage_id.as_str()).unwrap_or(""),
        "chapterMapType": c.chapter_map.unwrap_or(0), "selectMapType": 0, "locationId": 0,
        "startTalkId": "", "start": OPEN, "end": CLOSE, "stageType": c.stage_type,
        "startConditionItemList": [], "startConditionFlg": true, "startConditionText": "",
        "stageList": stages
    })
}

fn enemy_info(statue_id: &str, level: i64) -> Value {
    let mut v = collection::battle_statue_info(&collection::OwnedStatue {
        uid: 0,
        statue_id: statue_id.to_string(),
        level,
        exp: 0,
        get_date: String::new(),
        tree: Vec::new(),
        boost: 0,
    });
    v["useAttr"] = json!(3); // EnemyOnly
                             // Enemy teams have no assists, so no assist skill or abilities either.
    v["dtAssistSkillInfo"] = json!({});
    v["assistAbilityList"] = json!([]);
    v["dtAssistAbilityList"] = json!([]);
    v
}

fn star_list(c: &ChapterDef, s: &StageDef, p: &Progress) -> Vec<Value> {
    let done = p.stars.get(&s.stage_id);
    let rows = if c.stage_type == 1 {
        dt_missions(s)
    } else {
        action_missions(s)
    };
    rows.iter()
        .enumerate()
        .map(|(i, (ty, label, param))| {
            json!({
                "starNum": i + 1, "starTarget": ty, "comment": label, "param": param,
                "clearFlg": done.is_some_and(|d| d.contains(ty)) as i64
            })
        })
        .collect()
}

/// `AreaInfo.clearAreaType` of our tactical areas: DTBattleClearAreaType KILL_ALL (1), the area
/// ends when every enemy is dead (docs/research/11 §3; 0xEBD730).
pub const DT_CLEAR_AREA_TYPE: i64 = 1;
/// `AreaInfo.clearWaveNum` of our action areas.
pub const ACTION_CLEAR_WAVE_NUM: i64 = 1;

/// The stage's clear-condition label, `StageInfo.text`. The client shows it under "Clear
/// Conditions" in the battle pause menu (`BattlePauseUIController.SetupUI` 0xC09284:
/// questPurposeText = GetString(text)), as the title beside the stage name in the Quest Results
/// header (`BattleResultUIController.SetUI` 0xC0DFB8: titleText = GetString(text), stageIdText =
/// the stageId label) and in the stage information window (0xE0EDD4). The START banner does not
/// read it: it picks `Areachange_cleartext_00N` from the area itself
/// (`BattleSceneBaseControllerData.GetGoalPurposeText` 0xEC2A98 for tactical battles,
/// `BizarreQuestManager.GetCurrentAreaGoalPurposeText` 0xE04608 for action ones). With no time or
/// turn limits that is 001 "Defeat all enemies", or 002 "Defeat the boss" for a tactical area of
/// clearAreaType 2 (KILL_BOSS) or an action area whose clearWaveNum is not -1. We send the
/// StageText_JP stage label with the same text (`STAGE_CLEAR_TEXT_01`/`_02`), so the pause menu
/// and the results agree with the banner. (Build 43 sent the stage id, which is the stage-name
/// label: "Part 3" showed in both places.)
pub fn clear_text_label(
    stage_type: i64,
    clear_area_type: i64,
    clear_wave_num: i64,
) -> &'static str {
    let boss = if stage_type == 1 {
        clear_area_type == 2
    } else {
        clear_wave_num != -1
    };
    if boss {
        "STAGE_CLEAR_TEXT_02"
    } else {
        "STAGE_CLEAR_TEXT_01"
    }
}

pub fn stage_info(c: &ChapterDef, s: &StageDef, n: usize, p: &Progress) -> Value {
    let cleared = p.cleared.contains(&s.stage_id);
    let text = clear_text_label(c.stage_type, DT_CLEAR_AREA_TYPE, ACTION_CLEAR_WAVE_NUM);
    json!({
        "stageId": s.stage_id, "name": s.stage_id, "stageNo": n + 1, "stageDifficulty": 0, "type": 0,
        "text": text, "startTalkId": "", "endTalkId": "",
        "startConditionItemList": [], "startConditionList": [], "startConditionFlg": true,
        "startConditionText": "", "areaMax": s.areas.len().max(1), "useMentality": 0, "openSetting": 1,
        "nextStageIdList": c.stages.get(n + 1).map(|x| vec![x.stage_id.clone()]).unwrap_or_default(),
        // The stage window lists steadyItemSet as the clear reward: the gold a clear pays.
        // (RewardItemSet {dataType 5 = Money, dataId: string, name, count}. dataId is a string
        // the stage window parses with Int32.Parse (ItemIconController.SetThumnail), so it must
        // hold a number: "" threw, the window never filled in and the battle could not start.)
        // Mission rows: stage window, battle end and result screen all read this list.
        "starList": star_list(c, s, p), "rewardItemSet": [], "reward3StarsItemSet": [],
        "steadyItemSet": [{ "dataType": 5, "dataId": "0", "name": "", "count": s.gold }],
        "bossDropItemSet": [], "useStamina": s.use_stamina, "gainRankExp": s.gain_rank_exp,
        "mindGashaPoint": 0, "playCount": p.play_counts.get(&s.stage_id).copied().unwrap_or(0),
        "clearFlg": cleared as i64, "clearCount": cleared as i64, "clearRank": if cleared { 4 } else { 0 },
        "specialRewardFlg": 0, "questTips": quest_tips(&s.stage_id), "meisyoId": 0, "limitTime": 0, "endureTime": 0,
        "enemyList": s.enemies.iter().map(|e| enemy_info(e, s.enemy_level)).collect::<Vec<_>>(),
        "staminaCoefficientList": { "rate": 1.0, "add": 0 },
        "expCoefficientList": { "rate": 1.0, "add": 0 },
        "goldCoefficientList": { "rate": 1.0, "add": 0 },
        // High-score stages list their scoring rule (the battle's condition text, "Scored on:
        // ...") and show the best score on the stage banner; -1 hides the banner's high-score box
        // (BizarreStageBannerController.SetDtBattleIcon, docs/research/25-events-raids.md).
        "bizarreEffectList": [], "limitTurn": 0, "endureTurn": 0,
        "eventPointSettingList": crate::services::event::point_settings(&s.stage_id),
        "dayNight": 0, "clearStarList": [], "useStatueCount": 3,
        "highScore": crate::services::event::stage_high_score(p, &s.stage_id),
        "cannotContinue": 0, "presetTeamId": ""
    })
}

/// AI for story enemies without an SP skill row: an attack-only AI from the player's aipack (an
/// empty id would fall back to the player's auto-play AI).
pub const DT_ENEMY_AI: &str = "zako01_cmn";

/// AI for a tactical boss with an SP row (the aipack's "「通常」「スキル」２「SPスキル」予兆"): attack,
/// skill, attack, skill, then an SP charged on turn 5 (TurnData.ChargeFlag 2, the client's turn
/// countdown and "!!" omen; the turn falls back to an attack when the skill is not ready).
pub const DT_BOSS_AI: &str = "boss_interval_5_sp";

/// AI for a tactical mob with an SP row (the aipack's "「通常」「通常」「SP１」"): two attacks, then a
/// charged SP on turn 3.
pub const DT_MOB_SP_AI: &str = "zako01_interval_2_sp";

/// The tactical AI table for an enemy (docs/research/11 §3). The tables and their charge flags are
/// the client's own (aipack, H); which enemy used which one is undocumented, so this split is
/// jdr-default (L). An enemy with no SP row keeps the attack-only table, since an SP turn would
/// have nothing to use (`CharacterAiObserver.checkSkillAvailable` 0xEDB9F0).
pub fn dt_enemy_ai(statue_id: &str, boss: bool) -> &'static str {
    let has_sp = collection::find(statue_id).is_some_and(|d| d.dt_skills.iter().any(|s| s.special));
    match (has_sp, boss) {
        (false, _) => DT_ENEMY_AI,
        (true, true) => DT_BOSS_AI,
        (true, false) => DT_MOB_SP_AI,
    }
}

/// Our pattern in area_position_pattern_table (server/content/masterdata).
pub const DT_FORMATION: &str = "JDR_DT_DEFAULT";

/// Spawn points of the action-battle area scenes (server/content/action_areas.json).
pub const ACTION_AREAS_JSON: &str = include_str!("../../content/action_areas.json");

/// The first spawn group (`WAVE_<X>`, alphabetically) of an action area scene and its number of
/// spawn points.
fn action_wave_group(area: &str) -> Option<(String, i64)> {
    static CELL: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    let doc = CELL.get_or_init(|| serde_json::from_str(ACTION_AREAS_JSON).unwrap_or(Value::Null));
    doc["areas"][area]["waves"]
        .as_object()?
        .iter()
        .find_map(|(k, v)| Some((k.clone(), v.as_i64().filter(|&n| n > 0)?)))
}

/// Whether the statue's model has an action-mode action set (actionset_statue_<psid>); ten late
/// statues only have the tactical one and are left out of action waves.
fn has_action_set(statue_id: &str) -> bool {
    static CELL: std::sync::OnceLock<std::collections::HashSet<String>> =
        std::sync::OnceLock::new();
    let sets = CELL.get_or_init(|| {
        let doc: Value = serde_json::from_str(ACTION_AREAS_JSON).unwrap_or(Value::Null);
        doc["actionSets"]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(str::to_owned))
                    .collect()
            })
            .unwrap_or_default()
    });
    collection::find(statue_id)
        .and_then(|d| d.model_data_list.first())
        .and_then(|m| m.split('_').next())
        .is_some_and(|psid| sets.contains(psid))
}

/// Action AIs (aipack's AIType list): 7 a balanced melee mob with frequent attacks, 13 the ranged
/// one, 14 the generic boss.
const ACTION_AI_MOB: i64 = 7;
const ACTION_AI_RANGED: i64 = 13;
const ACTION_AI_BOSS: i64 = 14;

/// The battle description: one AreaInfo per area scene, one wave of the stage's enemies each.
///
/// Action areas (docs/research/30-action-battle.md): `GameObjectSpawnManager.SetupSpawnData`
/// 0xDB9CAC starts a spawn group at each new `waveNum` (rows of type `RESPAWN` or `TRIGGER` set the
/// group up) and creates one enemy per row of type `NORMAL_SET`; `SpawnData.Init` 0xCB1E9C finds
/// the row's `pivot` with GameObject.Find and spawns at its child number `offset`. So every enemy
/// is a `NORMAL_SET` row on the area scene's first `WAVE_<X>` group, one spawn point each.
pub fn area_list(c: &ChapterDef, s: &StageDef) -> Vec<Value> {
    let areas: Vec<String> = if s.areas.is_empty() {
        vec![String::new()]
    } else {
        s.areas.clone()
    };
    areas
        .iter()
        .enumerate()
        .map(|(i, area)| {
            let last_stage = c.stages.last().is_some_and(|l| l.stage_id == s.stage_id);
            let group = action_wave_group(area);
            let waves: Vec<Value> = match &group {
                Some((pivot, points)) => s
                    .enemies
                    .iter()
                    .filter(|e| has_action_set(e))
                    .enumerate()
                    .map(|(k, e)| {
                        let boss = i + 1 == areas.len() && k == 0;
                        let ai = if boss {
                            ACTION_AI_BOSS
                        } else if collection::is_ranged(e) {
                            ACTION_AI_RANGED
                        } else {
                            ACTION_AI_MOB
                        };
                        json!({ "areaId": area, "waveNum": 1, "type": "NORMAL_SET", "pivot": pivot,
                                "offset": k as i64 % points, "enemyStatueInfo": enemy_info(e, s.enemy_level),
                                "AIId": ai, "dropList": [], "label": "", "cutinEvent": 0, "cameraTarget": "",
                                "intervalTime": 0, "spawnNum": 1, "disappear": 0, "bossFlag": boss as i64 })
                    })
                    .collect(),
                None => Vec::new(),
            };
            let dt_settings: Vec<Value> = s
                .enemies
                .iter()
                .enumerate()
                .map(|(k, e)| {
                    // The boss of any stage (the first enemy of its last area) gets the omen boss
                    // table.
                    let ai = dt_enemy_ai(e, i + 1 == areas.len() && k == 0);
                    json!({ "enemyStatueInfo": enemy_info(e, s.enemy_level), "seq": k + 1,
                            "difficultyTable": "", "difficultyLevel": 1, "AiId": ai, "fastStrike": false,
                            "enemySkillTable": "", "dropList": [], "disappear": 0, "hideEnemyInfo": 0,
                            // The boss intro (script camera 201, a crane up to a tilted shot and
                            // the name card; docs/research/31 §1) for the boss of a chapter's last
                            // stage: the first enemy of its last area.
                            "bossFlag": (last_stage && i + 1 == areas.len() && k == 0) as i64, "backFlag": 0 })
                })
                .collect();
            json!({
                "areaNum": i + 1, "areaId": area, "areaScene": area.to_uppercase(),
                "areaEventId": "", "endEventId": "", "bizarreEffectId": "", "mapId": s.map_id,
                "dayNight": 0, "vampireDayNight": 0, "mapCamera": 0, "startCamera": 0, "bgmCueId": 0,
                "rotate": 0, "levelEditId": "", "instanceObjType": 0, "startWipe": 1, "endWipe": 1,
                "clearWaveNum": ACTION_CLEAR_WAVE_NUM, "limitTime": 0, "endureTime": 0,
                "waveList": if c.stage_type == 0 { waves } else { Vec::new() },
                "mapGimmickInfo": {}, "mapPoint": 0,
                // Tactical areas place units by this area_position_pattern_table row.
                "formation": if c.stage_type == 1 { DT_FORMATION } else { "" },
                "clearAreaType": DT_CLEAR_AREA_TYPE, "limitTurn": 0,
                "areaSettingList": if c.stage_type == 1 { dt_settings } else { Vec::new() }
            })
        })
        .collect()
}

/// Team by number and battle type; a missing team or one without a leader falls back to the main
/// team of that type.
pub fn team_for(c: &Collection, stage_type: i64, team_no: i64) -> Option<&collection::Team> {
    c.teams
        .iter()
        .find(|t| t.stage_type == stage_type && t.team_num == team_no && t.slots[0] != 0)
        .or_else(|| collection::main_team(c, stage_type))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The daily rotation (docs/research/13-menus.md, Quest Select): category 6 + weekday, the
    /// weekday turning at 04:00 JST, every weekday with its own tile and chapters.
    #[test]
    fn the_daily_tile_follows_the_weekday_from_4am_jst() {
        // 2026-11-16 (a Monday) 04:00 JST = 2026-11-15 19:00 UTC.
        let monday_4am = 1_794_769_200;
        assert_eq!(jdr_core::clock::format(monday_4am), "2026/11/16 04:00:00");
        assert_eq!(
            daily_on(monday_4am - 1).unwrap().category,
            6,
            "Sunday until 04:00"
        );
        for d in 0..7 {
            let tile = daily_on(monday_4am + d * 86_400).unwrap();
            assert_eq!(tile.category, 6 + (1 + d) % 7);
            assert!(chapters().iter().any(|c| c.category == tile.category));
        }
    }

    #[test]
    fn missions_and_tips_name_real_labels() {
        let tr = crate::l10n::Translations::embedded().unwrap();
        let has = |label: &str| {
            ["DTB_QuestMission_JP", "TipsTitle_JP", "TipsText_JP"]
                .iter()
                .any(|t| tr.english(&format!("text:{t}:{label}")).is_some())
        };
        let c = chapters().iter().find(|c| c.stage_type == 1).unwrap();
        let s = &c.stages[0];
        let mut p = Progress::default();
        let info = stage_info(c, s, 0, &p);
        let stars = info["starList"].as_array().unwrap();
        assert_eq!(stars.len(), 3);
        for st in stars {
            assert!(has(st["comment"].as_str().unwrap()), "{st}");
            assert!((1..=16).contains(&st["starTarget"].as_i64().unwrap()));
            assert_eq!(st["clearFlg"], 0);
        }
        assert_eq!(stars[2]["starTarget"], 10, "turn limit mission");
        assert!(stars[2]["param"].as_str().unwrap().parse::<i64>().unwrap() >= 10);
        let tips = &info["questTips"];
        assert!(
            has(tips["tipsTitleText"].as_str().unwrap()) && has(tips["tipsText"].as_str().unwrap())
        );
        assert!(tips["tipsPicture"]
            .as_str()
            .unwrap()
            .starts_with("ui_tips_"));
        // Every tip number we pick has both labels translated.
        for n in TIPS {
            assert!(
                has(&format!("TipsTitle_{n:03}")) && has(&format!("TipsText_{n:03}")),
                "{n}"
            );
        }
        // Cleared missions light their stars.
        p.stars
            .insert(s.stage_id.clone(), [1, 10].into_iter().collect());
        let info = stage_info(c, s, 0, &p);
        let lit: Vec<i64> = info["starList"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["clearFlg"].as_i64().unwrap())
            .collect();
        assert_eq!(lit, [1, 0, 1]);
    }

    /// Build 44: `StageInfo.text` is the clear condition the pause menu and the Quest Results
    /// header show (Build 43 sent the stage id, the stage-name label: "Part 3" twice). It must
    /// match the START banner's choice from the area (clearAreaType / clearWaveNum) and name a
    /// StageText_JP label with English.
    #[test]
    fn stage_text_is_the_clear_condition() {
        let tr = crate::l10n::Translations::embedded().unwrap();
        let english = |label: &str| tr.english(&format!("text:StageText_JP:{label}"));
        // The client's choice with no time or turn limits.
        assert_eq!(clear_text_label(1, 1, 1), "STAGE_CLEAR_TEXT_01");
        assert_eq!(clear_text_label(1, 2, 1), "STAGE_CLEAR_TEXT_02");
        assert_eq!(clear_text_label(0, 1, -1), "STAGE_CLEAR_TEXT_01");
        assert_eq!(clear_text_label(0, 1, 1), "STAGE_CLEAR_TEXT_02");
        for stage_type in [0, 1] {
            let c = chapters()
                .iter()
                .find(|c| c.stage_type == stage_type)
                .unwrap();
            for (n, s) in c.stages.iter().enumerate() {
                let info = stage_info(c, s, n, &Progress::default());
                let text = info["text"].as_str().unwrap();
                assert_ne!(text, s.stage_id, "the stage id is the name label");
                let area = &area_list(c, s)[0];
                let want = clear_text_label(
                    stage_type,
                    area["clearAreaType"].as_i64().unwrap(),
                    area["clearWaveNum"].as_i64().unwrap(),
                );
                assert_eq!(text, want, "{}", s.stage_id);
                assert!(english(text).is_some(), "{text}");
            }
        }
        // The owner's stage (Chapter 2 Part 3, tactical): "Defeat all enemies", as on the banner.
        let (c, s) = chapters()
            .iter()
            .filter(|c| c.stage_type == 1)
            .find_map(|c| {
                c.stages
                    .iter()
                    .find(|s| s.stage_id.ends_with("_402_03"))
                    .map(|s| (c, s))
            })
            .unwrap();
        let text = stage_info(c, s, 2, &Progress::default())["text"].clone();
        assert_eq!(text, "STAGE_CLEAR_TEXT_01");
        assert_eq!(
            english("STAGE_CLEAR_TEXT_01"),
            english("Areachange_cleartext_001")
        );
        assert_eq!(english("STAGE_CLEAR_TEXT_01"), Some("Defeat all enemies"));
    }

    /// Story stages with wiki missions send them; other action stages the default three.
    #[test]
    fn action_stages_send_the_wiki_missions() {
        let types = |id: &str| -> Vec<i64> {
            let (c, s) = find_stage(id).unwrap();
            stage_info(c, s, 0, &Progress::default())["starList"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x["starTarget"].as_i64().unwrap())
                .collect()
        };
        // Gamerch 第１章 第１話: clear the quest, all survive, use an SP skill.
        assert_eq!(types("STAGE_ST_00_01"), [14, 7, 22]);
        // Bahamut snA=969 (research-b43): the old-mode final stage, defeat the boss with a skill.
        assert_eq!(types("STAGE_ST_25_05"), [14, 7, 26]);
        // JoJo Wiki's boss list keeps its SP-skill wording for chapter 25 (the conflict is noted).
        assert_eq!(types("STAGE_ST_24_05"), [14, 7, 27]);
        // Stage-count conflict with the wiki (ST_01): the default three.
        assert_eq!(types("STAGE_ST_01_01"), [7, 8, 20]);
    }

    /// Action stages list three QuestMissionClearType missions with the game's own labels
    /// (docs/research/11 §3); tactical stages keep their DT types.
    #[test]
    fn action_stages_list_their_own_missions() {
        let tr = crate::l10n::Translations::embedded().unwrap();
        for (c, s) in chapters()
            .iter()
            .filter(|c| c.stage_type == 0)
            .flat_map(|c| c.stages.iter().map(move |s| (c, s)))
        {
            let info = stage_info(c, s, 0, &Progress::default());
            let stars = info["starList"].as_array().unwrap();
            assert_eq!(stars.len(), 3, "{}", c.chapter_id);
            for st in stars {
                let t = st["starTarget"].as_i64().unwrap();
                assert!(mission_types(0).contains(&t), "{st}");
                // QuestMissionText_<type + 2> (3 = UseSupport 1, 49 = NoContinue 47).
                let label = st["comment"].as_str().unwrap();
                assert_eq!(label, format!("QuestMissionText_{}", t + 2));
                assert!(
                    tr.english(&format!("text:QuestMission_JP:{label}"))
                        .is_some(),
                    "{label}"
                );
                assert_eq!(st["param"], "", "the action check does not read param");
                assert_eq!(st["clearFlg"], 0);
            }
        }
        // Saved missions light their stars; types from other stages do not.
        let c = chapters().iter().find(|c| c.stage_type == 0).unwrap();
        let s = &c.stages[0];
        let mut p = Progress::default();
        p.stars
            .insert(s.stage_id.clone(), [7, 22, 1].into_iter().collect());
        let lit: Vec<i64> = stage_info(c, s, 0, &p)["starList"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["clearFlg"].as_i64().unwrap())
            .collect();
        assert_eq!(lit, [0, 1, 1]);
        // Tactical stages are unchanged.
        let t = chapters().iter().find(|c| c.stage_type == 1).unwrap();
        let targets: Vec<i64> = stage_info(t, &t.stages[0], 0, &Progress::default())["starList"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["starTarget"].as_i64().unwrap())
            .collect();
        assert_eq!(targets, [1, 2, 10]);
        assert_eq!(mission_types(1), 1..=16);
    }

    #[test]
    fn action_waves_use_the_scene_spawn_points() {
        // GameObjectSpawnManager.SetupSpawnData creates enemies only from NORMAL_SET rows, and
        // SpawnData.Init finds the pivot by name in the area scene (docs/research/30).
        let doc: Value = serde_json::from_str(ACTION_AREAS_JSON).unwrap();
        let mut rows = 0;
        for c in chapters().iter().filter(|c| c.stage_type == 0) {
            for s in &c.stages {
                for (i, a) in area_list(c, s).iter().enumerate() {
                    let area = s.areas.get(i).cloned().unwrap_or_default();
                    for w in a["waveList"].as_array().unwrap() {
                        assert_eq!(w["type"], "NORMAL_SET");
                        let pivot = w["pivot"].as_str().unwrap();
                        let points = doc["areas"][&area]["waves"][pivot].as_i64().unwrap();
                        assert!(w["offset"].as_i64().unwrap() < points, "{area} {pivot}");
                        assert!(has_action_set(
                            w["enemyStatueInfo"]["statueId"].as_str().unwrap()
                        ));
                        rows += 1;
                    }
                }
            }
        }
        assert!(rows > 500, "{rows}");
        // Tactical stages have no waves (their enemies are in areaSettingList).
        let c = chapters().iter().find(|c| c.stage_type == 1).unwrap();
        assert!(area_list(c, &c.stages[0])[0]["waveList"]
            .as_array()
            .unwrap()
            .is_empty());
        // The boss intro: only the first enemy of the last area of a chapter's last stage.
        let last = c.stages.last().unwrap();
        let areas = area_list(c, last);
        let flags: i64 = areas
            .iter()
            .flat_map(|a| a["areaSettingList"].as_array().unwrap().iter())
            .map(|e| e["bossFlag"].as_i64().unwrap())
            .sum();
        assert_eq!(flags, 1, "one boss");
        assert_eq!(areas.last().unwrap()["areaSettingList"][0]["bossFlag"], 1);
    }

    #[test]
    fn content_loads() {
        assert!(chapters().len() > 50);
        let (c, s) = find_stage(&chapters()[1].stages[0].stage_id).unwrap();
        let info = chapter_info(c, &Progress::default());
        assert_eq!(info["stageList"].as_array().unwrap().len(), c.stages.len());
        assert!(info["name"].as_str().unwrap().starts_with("CHAPTER_NAME_"));
        let a = area_list(c, s);
        assert!(!a.is_empty());
        assert!(!s.enemies.is_empty());
    }
}
