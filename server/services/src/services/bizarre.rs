//! `/bizarre/*` and `/support/support_user_s`: the story quest flow.

use crate::accounts::{Change, Profile};
use crate::app::{ApiError, ApiResult};
use crate::collection;
use crate::quests::{self, PendingBattle, STORY_CATEGORY};
use crate::services::statue::{profile, with_profile};
use crate::services::{dungeon, ok, support};
use crate::Ctx;
use jdr_core::envelope::RequestEnvelope;
use jdr_core::log;
use serde_json::{json, Value};

/// `BizarreSelectResponse`: the story button (daily and event categories come later).
pub fn get_bizarre_select(_ctx: &Ctx, _env: &RequestEnvelope) -> ApiResult {
    // Tiles by bannerType (1 story, 2 daily, 3 event); `category` is what a tapped tile asks
    // bizarre_list for. Every string must be a string: a null bannerFileName or eventMasterId
    // crashes the screen (docs/research/13-menus.md, Quest Select).
    let (open, close) = ("2020-01-01 00:00:00", "2099-12-31 23:59:59");
    let mut list = vec![quests::story_quest_info()];
    if let Some(d) = quests::daily_today() {
        list.push(
            json!({ "questHomeId": "DY", "category": d.category, "bannerType": 2,
            "bannerFileName": d.banner, "day": d.category - 6, "Priority": 2, "eventMasterId": "",
            "startDate": open, "endDate": close }),
        );
    }
    let mut campaigns = Vec::new();
    for (i, e) in quests::events().iter().enumerate() {
        list.push(
            json!({ "questHomeId": "EV", "category": e.category, "bannerType": 3,
            "bannerFileName": e.banner, "day": 0, "Priority": 3 + i, "eventMasterId": e.event_id,
            "startDate": open, "endDate": close }),
        );
        // Campaign Info: shown with bizarreHomeFlag, opens s3_url + htmlLink in the web view
        // (our web module answers any path).
        campaigns.push(json!({ "eventCampaignId": e.event_id, "banner": e.banner,
            "htmlLink": format!("/information/campaign_{}.html", e.event_id),
            "signboardPriority": i + 1, "bizarreHomeFlag": true, "signboardParam": "" }));
    }
    // The campaign banners of the player's files (`ec_<id>_..._start`), after the events.
    let n = campaigns.len();
    for (i, c) in quests::campaigns().iter().enumerate() {
        campaigns.push(
            json!({ "eventCampaignId": c.campaign_id, "banner": c.banner,
            "htmlLink": format!("/information/campaign_{}.html", c.campaign_id),
            "signboardPriority": n + i + 1, "bizarreHomeFlag": true, "signboardParam": "" }),
        );
    }
    // dungeonLockFlg 0 opens the Labyrinth tile (docs/research/22-labyrinth.md).
    ok(json!({ "questList": list, "eventCampaignList": campaigns, "dungeonLockFlg": 0 }))
}

/// `BizarreListResponse` for a category: every story chapter (action and tactical; the client
/// splits them by `stageType`). All chapters are open (offline sandbox).
pub fn bizarre_list(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let p = profile(ctx, env)?;
    let category = env
        .param
        .get("category")
        .and_then(Value::as_i64)
        .unwrap_or(STORY_CATEGORY);
    let list: Vec<Value> = quests::chapters()
        .iter()
        .filter(|c| c.category == category)
        .map(|c| quests::chapter_info(c, &p.progress))
        .collect();
    // Event Home: eventInfo by the event's kind (services/event.rs). Outside an event (story,
    // daily) the client does not read it. raidInfo is never read by Event Home in 3.12
    // (UpdateUiRaidBoss has no caller); it carries an inactive raid (services/raid.rs).
    let event_info = quests::event_for_category(category)
        .map(|e| crate::services::event::event_info(&p, e))
        .unwrap_or_else(|| json!({}));
    ok(json!({ "chapterList": list, "eventInfo": event_info,
               "raidInfo": crate::services::raid::raid_info() }))
}

/// `StageListResponse` for one chapter.
pub fn stage_list(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let p = profile(ctx, env)?;
    let id = env
        .param
        .get("chapterId")
        .and_then(Value::as_str)
        .unwrap_or("");
    let list: Vec<Value> = quests::chapters()
        .iter()
        .find(|c| c.chapter_id == id)
        .map(|c| {
            c.stages
                .iter()
                .enumerate()
                .map(|(i, s)| quests::stage_info(c, s, i, &p.progress))
                .collect()
        })
        .unwrap_or_default();
    ok(json!({ "stageList": list }))
}

/// `CheckTimedChapterResponse`: no timed chapters offline.
pub fn check_timed_chapter(_ctx: &Ctx, _env: &RequestEnvelope) -> ApiResult {
    ok(json!({ "chapterList": [] }))
}

/// `SupportUserResponse`: today's AI supporters (services/support.rs; no other players offline).
pub fn support_user_s(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let p = profile(ctx, env)?;
    ok(support::support_list(&p, jdr_core::clock::now()))
}

/// `BizarreStartResponse`: the battle description for the chosen stage and team.
pub fn bizarre_start(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let stage_id = env
        .param
        .get("stageId")
        .and_then(Value::as_str)
        .unwrap_or("");
    if dungeon::is_dungeon_battle(env, stage_id) {
        return dungeon::bizarre_start(ctx, env, stage_id);
    }
    let (c, s) = quests::find_stage(stage_id)
        .ok_or_else(|| ApiError::Internal(format!("unknown stage {stage_id:?}")))?;
    let team_no = env.param.get("teamNo").and_then(Value::as_i64).unwrap_or(1);
    // The supporter picked on the support list (an id we handed out; anything else: none).
    let support = env
        .param
        .get("supportId")
        .and_then(Value::as_str)
        .and_then(support::Supporter::parse);
    let (p, team) = with_profile(ctx, env, |p| {
        let team = quests::team_for(&p.collection, c.stage_type, team_no).cloned();
        *p.progress
            .play_counts
            .entry(stage_id.to_string())
            .or_insert(0) += 1;
        p.progress.pending = team.as_ref().map(|t| PendingBattle {
            stage_id: stage_id.to_string(),
            stage_type: t.stage_type,
            team_num: t.team_num,
            support: support.as_ref().map(|s| s.id.clone()),
        });
        (team, Change::Bookkeeping)
    })?;
    let mut reply = battle_reply(&p, c, s, team.as_ref());
    reply["tarotInfo"] = json!({});
    ok(reply)
}

/// The battle's `supportUserInfo`: the supporter of the pending battle as a mutual friend (the
/// tactical battle applies its statue's leader ability), else `{}` (none).
fn support_info(p: &Profile) -> Value {
    battle_support(p.progress.pending.as_ref())
}

/// The `supportUserInfo` of a battle: its supporter as a mutual friend, else `{}`.
fn battle_support(b: Option<&PendingBattle>) -> Value {
    b.and_then(|b| b.support.as_deref())
        .and_then(support::Supporter::parse)
        .map(|s| support::battle_support_info(&s, jdr_core::clock::now()))
        .unwrap_or_else(|| json!({}))
}

/// The battle description `bizarre_start` and `bizarre_resumption` share for a story, daily or
/// event stage: the areas, the chapter, the stage and the team.
fn battle_reply(
    p: &Profile,
    c: &quests::ChapterDef,
    s: &quests::StageDef,
    team: Option<&collection::Team>,
) -> Value {
    let team = team
        .map(|t| collection::team_info(&p.collection, t))
        .unwrap_or_else(|| json!({}));
    let n = c
        .stages
        .iter()
        .position(|x| x.stage_id == s.stage_id)
        .unwrap_or(0);
    json!({
        "userInfo": crate::services::user::user_info(p),
        "areaList": quests::area_list(c, s), "minigameInfo": {}, "supportUserInfo": support_info(p),
        "chapterInfo": quests::chapter_info(c, &p.progress),
        "teamInfo": team, "stageInfo": quests::stage_info(c, s, n, &p.progress),
        "continueCount": 0, "dungeonId": "", "floorNum": 0,
        "seed": (jdr_core::clock::now() & 0x7fff_ffff)
    })
}

/// The story, daily or event battle `bizarre_start` began and no `bizarre_end` settled.
fn suspended_story_battle(
    p: &Profile,
) -> Option<(&'static quests::ChapterDef, &'static quests::StageDef)> {
    let b = p.progress.pending.as_ref()?;
    if crate::labyrinth::find_room(&b.stage_id).is_some() {
        return None;
    }
    quests::find_stage(&b.stage_id)
}

/// `/bizarre/bizarre_resumption` (My Page, every load; docs/research/22 §1.8): status 10000 with
/// the suspended battle makes the client ask "Resume?" (Client_Mes_0009, or Client_Mes_0010 when
/// `dungeonId` is set); Yes replays it from this reply (`returnDestination` 1 Battle) or reopens the
/// labyrinth's card scene (0 TarotSelect), No sends `/bizarre/destruction`. 50301
/// (E_BIZALLE_NOT_START) when nothing is suspended. Suspended: a battle `bizarre_start` began and
/// no `bizarre_end` settled (story, daily, event or labyrinth room), or a labyrinth room paid for
/// whose Tarot pick was not made.
pub fn bizarre_resumption(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let Ok(p) = profile(ctx, env) else {
        return Err(ApiError::Status(E_NOT_START));
    };
    if let Some((c, s)) = suspended_story_battle(&p) {
        let team = p.progress.pending.as_ref().and_then(|b| {
            p.collection
                .teams
                .iter()
                .find(|t| t.stage_type == b.stage_type && t.team_num == b.team_num)
        });
        let mut reply = battle_reply(&p, c, s, team);
        for (k, v) in [
            ("returnDestination", json!(1)),
            ("selectTarotList", json!([])),
            ("usedTarotList", json!([])),
            ("isRaidDelete", json!(0)),
        ] {
            reply[k] = v;
        }
        log::line("bizarre", &format!("resumption offered: {}", s.stage_id));
        return ok(reply);
    }
    if let Some(reply) = dungeon::resumption(&p) {
        log::line(
            "dungeon",
            &format!(
                "resumption offered: {} ({})",
                reply["stageInfo"]["stageId"].as_str().unwrap_or(""),
                if reply["returnDestination"] == 1 {
                    "battle"
                } else {
                    "tarot select"
                }
            ),
        );
        return ok(reply);
    }
    Err(ApiError::Status(E_NOT_START))
}

/// E_BIZALLE_NOT_START: nothing to resume.
const E_NOT_START: i64 = 50301;

/// `BizarreEndResponse`: for the battle `bizarre_start` began, records a clear (result 0) and
/// grants gold, rank EXP and statue EXP to the team that fought, once (a resent request pays
/// Friend Points per quest clear (the wiki gives 10 for stage 1-1 without a friend; ours for all).
pub const FRIEND_POINTS_PER_CLEAR: i64 = 10;

/// nothing more).
pub fn bizarre_end(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let stage_id = env
        .param
        .get("stageId")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let result = env.param.get("result").and_then(Value::as_i64);
    if result.is_none() {
        // BattleResult.Success is 0 (docs/research/10-content.md §3.9, medium confidence).
        log::line(
            "bizarre",
            "WARN bizarre_end without `result`; counted as a win",
        );
    }
    let won = result.unwrap_or(0) == 0;
    if dungeon::is_dungeon_battle(env, &stage_id) {
        return dungeon::bizarre_end(ctx, env, &stage_id, won);
    }
    let found = quests::find_stage(&stage_id);
    let event = found.and_then(|(c, _)| quests::event_for_category(c.category));
    let mut settled: Option<crate::services::event::Settlement> = None;
    let mut support_points = 0;
    // The supporter, read from the battle as it is settled (the result screen's Support portrait;
    // `support_info` would find nothing once the battle is taken).
    let mut support_user = json!({});
    let mut first_reward = Vec::new();
    let mut star_reward = Vec::new();
    let (p, (paid, team)) = with_profile(ctx, env, |p| {
        let pending = p.progress.pending.take_if(|b| b.stage_id == stage_id);
        support_user = battle_support(pending.as_ref());
        let supported = pending.as_ref().is_some_and(|b| b.support.is_some());
        let team = pending.as_ref().and_then(|b| {
            p.collection
                .teams
                .iter()
                .find(|t| t.stage_type == b.stage_type && t.team_num == b.team_num)
                .cloned()
        });
        match (won, found, pending.is_some()) {
            (true, Some((c, s)), true) => {
                let first_clear = p.progress.cleared.insert(stage_id.clone());
                let goals = quests::stage_mission_types(c, s);
                let all_done = |p: &Profile| {
                    p.progress
                        .stars
                        .get(&stage_id)
                        .is_some_and(|d| goals.iter().all(|t| d.contains(t)))
                };
                let had_all = all_done(p);
                // The client sends the missions it cleared ("1,2,10"; action stages e.g. "14,7,22");
                // keep them for the stars.
                let done = env
                    .param
                    .get("starClearList")
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let set = p.progress.stars.entry(stage_id.clone()).or_default();
                set.extend(
                    done.split(',')
                        .filter_map(|x| x.trim().parse::<i64>().ok())
                        .filter(|t| quests::mission_types(c.stage_type).contains(t)),
                );
                // The wiki's rewards, credited once: the first-clear reward on the first win, the
                // special (three-mission) reward on the win that first completes the three.
                if first_clear {
                    first_reward = s.first_clear_rewards();
                }
                if !had_all && all_done(p) {
                    star_reward = s.special_rewards();
                }
                for &(id, n) in first_reward.iter().chain(&star_reward) {
                    let (data_type, data_id) = crate::presents::reward_kind(id);
                    crate::services::present::apply(
                        p,
                        &crate::presents::Gift {
                            data_type,
                            data_id,
                            count: n,
                        },
                    );
                }
                p.gold += s.gold;
                p.friend_points += FRIEND_POINTS_PER_CLEAR;
                if supported {
                    support_points = support::SUPPORT_FRIEND_POINTS;
                    p.friend_points += support_points;
                }
                p.exp += s.gain_rank_exp;
                p.rank = collection::rank_for_exp(p.exp);
                let now = jdr_core::clock::now();
                let m = &mut p.progress.missions;
                m.bump("clear", 1, now);
                m.bump("exp", s.gain_rank_exp, now);
                m.bump("gold", s.gold, now);
                if found.is_some_and(|(c, _)| (6..=12).contains(&c.category)) {
                    m.bump("daily_quest", 1, now);
                }
                let uids = team.as_ref().map(|t| t.slots.to_vec()).unwrap_or_default();
                p.collection.add_statue_exp(&uids, s.gain_rank_exp);
                // Event quests pay by the event's kind (services/event.rs).
                if let (Some(e), Some((c, _))) = (event, found) {
                    settled = Some(crate::services::event::settle(
                        p,
                        e,
                        &c.chapter_id,
                        &stage_id,
                        team.as_ref(),
                        env,
                        now,
                    ));
                }
                ((Some(s), team), Change::Progress)
            }
            (_, _, true) => ((None, team), Change::Bookkeeping),
            _ => ((None, team), Change::None),
        }
    })?;
    if won && paid.is_none() {
        log::line(
            "bizarre",
            &format!(
                "bizarre_end for {stage_id:?} without a matching start: nothing paid (resent?)"
            ),
        );
    }
    let (gold, rank_exp) = paid.map(|s| (s.gold, s.gain_rank_exp)).unwrap_or((0, 0));
    let team = team
        .or_else(|| {
            found.and_then(|(c, _)| collection::main_team(&p.collection, c.stage_type).cloned())
        })
        .map(|t| collection::team_info(&p.collection, &t))
        .unwrap_or_else(|| json!({}));
    // eventResult (never null): type 1 points, 3 items, 8 high-score shop items, else 0.
    let (event_result, now_point, old_result) = match settled {
        Some(s) => (s.event_result, s.now_point, s.old_result),
        None => (no_event(), 0, crate::services::event::no_ranking_result()),
    };
    end_response(
        &p,
        env,
        EndInfo {
            won,
            gold,
            rank_exp,
            team,
            event_result,
            clear: 0,
            gameover: 0,
            friend_points: if paid.is_some() {
                FRIEND_POINTS_PER_CLEAR + support_points
            } else {
                0
            },
            now_point,
            old_result,
            support_user,
            first_reward,
            star_reward,
        },
    )
}

/// What a `BizarreEndResponse` reports besides the echo of the request.
pub(crate) struct EndInfo {
    pub won: bool,
    pub gold: i64,
    pub rank_exp: i64,
    pub team: Value,
    pub event_result: Value,
    /// `dungeonClearFlag` / `dungeonGameoverFlag` (labyrinth battles only).
    pub clear: i64,
    pub gameover: i64,
    /// Friend Points this battle earned (`mindGashaPoint`).
    pub friend_points: i64,
    /// `nowEventRankingPoint` and `oldEventRankingResultInfo` (high-score stages; services/event.rs).
    pub now_point: i64,
    pub old_result: Value,
    /// The battle's supporter as `bizarre_start` sent it (`{}`: none).
    pub support_user: Value,
    /// Rewards credited by this battle, as (item id, count): `firstRewardList` (the first-clear
    /// window) and `starRewardList` (the special-reward window).
    pub first_reward: Vec<(i64, i64)>,
    pub star_reward: Vec<(i64, i64)>,
}

/// `eventResult` of a battle outside an event (never null).
pub(crate) fn no_event() -> Value {
    json!({ "eventType": 0, "userEventPointAll": 0, "getUserEventPoint": 0, "eventRewardList": [], "getEventItemList": [] })
}

/// `BizarreEndResponse`, shared by story, event and labyrinth battles.
pub(crate) fn end_response(p: &Profile, env: &RequestEnvelope, e: EndInfo) -> ApiResult {
    let empty = || json!({ "itemSetIcon": "", "itemSetNum": 0, "statueList": [], "mindList": [], "itemList": [], "clanObjectList": [] });
    // BattleResultUIController.SetUI 0xC0DFB8 hands firstRewardList (+0x50) to the first-clear
    // window and starRewardList (+0x58) to the special-reward window (Setup 0xC0C17C each); a
    // window shows its set's itemList[0] (ItemIconController.SetItem(itemId, count)) and stays shut
    // when the set is empty.
    let set = |items: &[(i64, i64)]| {
        if items.is_empty() {
            return empty();
        }
        json!({ "itemSetIcon": "", "itemSetNum": items.len(), "statueList": [], "mindList": [],
                "clanObjectList": [],
                "itemList": items.iter().map(|&(id, n)| crate::items::reward_item(id, n)).collect::<Vec<_>>() })
    };
    ok(json!({
        "clearRank": if e.won { 4 } else { 0 },
        "starClearList": env.param.get("starClearList").cloned().unwrap_or(json!("")),
        "userInfo": crate::services::user::user_info(p),
        "rewardList": empty(), "dropList": empty(),
        "firstRewardList": set(&e.first_reward), "starRewardList": set(&e.star_reward),
        "newRecordFlg": 0, "teamInfo": e.team, "gold": e.gold, "rankExp": e.rank_exp, "levelExp": e.rank_exp,
        "mindGashaPoint": e.friend_points, "supportUserInfo": e.support_user,
        "eventResult": e.event_result,
        "dungeonClearFlag": e.clear, "dungeonGameoverFlag": e.gameover,
        // The result screen's high-score panel reads eventDataList.Count without a null check
        // (BattleResultHighScoreUIController.Setup 0xC0D4B4); an empty list shows no panel. With
        // rows it shows the stage's best (`point`, "-" on a first clear) against this battle's
        // `nowEventRankingPoint` and the client's own turn / damage values of the same modes.
        "nowEventRankingPoint": e.now_point, "oldEventRankingResultInfo": e.old_result,
        // A valid raidStageInfo (raidStageUid != 0) would make a raid boss appear, whose scenes
        // the player's files lack (services/raid.rs): always an inactive one.
        "raidStageInfo": crate::services::raid::inactive_stage(),
        "raidBossInfo": crate::services::raid::no_boss()
    }))
}

/// `BizarreContinueResponse`: continuing is free offline.
pub fn bizarre_continue(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    let p = profile(ctx, env)?;
    ok(json!({ "userInfo": crate::services::user::user_info(&p), "continueCount": 1 }))
}

/// `/bizarre/destruction {stageType}`: sent only when the player answers No to the resume dialog
/// (`DestroyBizarreResumption` 0xC37A48, its one caller). A suspended story battle is dropped
/// (nothing paid); a labyrinth run's suspended battle counts as retired and its Tarot pick is not
/// offered again (`dungeon::decline`).
pub fn destruction(ctx: &Ctx, env: &RequestEnvelope) -> ApiResult {
    with_profile(ctx, env, |p| {
        if suspended_story_battle(p).is_some() {
            p.progress.pending = None;
            return ((), Change::Bookkeeping);
        }
        if dungeon::decline(p) {
            return ((), Change::Progress);
        }
        ((), Change::None)
    })?;
    ok(json!({}))
}

#[cfg(test)]
mod tests {
    use crate::services::dispatch;
    use crate::Ctx;
    use jdr_core::envelope::RequestEnvelope;
    use jdr_core::settings::Settings;
    use serde_json::{json, Value};

    fn env(uuid: &str, param: Value) -> RequestEnvelope {
        RequestEnvelope {
            uuid: uuid.into(),
            session: String::new(),
            language: 1,
            date: 20261115103000,
            platform: 2,
            version: "vtest".into(),
            lz_accept: 1,
            lz_encode: 0,
            param,
        }
    }

    /// AI supporters (services/support.rs): the list walked against SupportUserResponse; a pick
    /// starts the battle with the supporter as a mutual friend (its whole statue, walked against
    /// BizarreStartResponse) and pays extra Friend Points on the clear.
    #[test]
    fn an_ai_supporter_joins_a_quest() {
        use crate::services::shapes::assert_complete;
        let dir = std::env::temp_dir().join(format!("jdr-support-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = Ctx::new(Settings::new(dir), false);
        let uuid = ctx.accounts.create(&[]).unwrap().uuid;
        let call = |path: &str, param: Value| {
            Value::Object(dispatch(&ctx, path, &env(&uuid, param)).0.unwrap())
        };
        let l = call(
            "/support/support_user_s",
            json!({"dummyFlg": 0, "stageType": 1}),
        );
        assert_complete("Jjs.SupportUserResponse", &l);
        let list = l["supportUserList"].as_array().unwrap();
        assert_eq!(list.len(), crate::services::support::SUPPORTERS);
        let pick = &list[0]["supportUserInfo"];
        assert_eq!(
            pick["followStatus"], 3,
            "the tactical battle uses FollowEach only"
        );
        assert!(pick["dtLeaderAbilityInfo"]["abilityId"].is_string());
        let c = crate::quests::chapters()
            .iter()
            .find(|c| c.stage_type == 1)
            .unwrap();
        let sid = c.stages[0].stage_id.clone();
        let st = call(
            "/bizarre/bizarre_start",
            json!({"stageId": sid, "teamNo": 1, "supportId": pick["id"]}),
        );
        assert_complete("Jjs.BizarreStartResponse", &st);
        let sup = &st["supportUserInfo"];
        assert_eq!(sup["id"], pick["id"]);
        assert_eq!(sup["followStatus"], 3);
        assert_eq!(
            sup["statueInfo"]["statueId"],
            pick["statueInfoSupport"]["statueId"]
        );
        assert_eq!(
            sup["statueInfo"]["dtLeaderAbilityInfo"]["abilityId"],
            pick["dtLeaderAbilityInfo"]["abilityId"]
        );
        let fp0 = ctx.accounts.get(&uuid).unwrap().unwrap().friend_points;
        let end = call(
            "/bizarre/bizarre_end",
            json!({"stageId": sid, "result": 0, "starClearList": ""}),
        );
        let paid = super::FRIEND_POINTS_PER_CLEAR + crate::services::support::SUPPORT_FRIEND_POINTS;
        assert_eq!(end["mindGashaPoint"], paid);
        assert_eq!(
            ctx.accounts.get(&uuid).unwrap().unwrap().friend_points,
            fp0 + paid
        );
        // The result screen shows the Support portrait from the supporter bizarre_start sent
        // (UserInfoMini.Valid needs the id), not `{}`.
        let back = &end["supportUserInfo"];
        assert_eq!(back["id"], sup["id"]);
        assert_eq!(back["username"], sup["username"]);
        assert_eq!(back["statueInfo"], sup["statueInfo"]);
        assert_eq!(back["followStatus"], 3);
        assert_eq!(end["clearRank"], 4);
        assert_complete("Jjs.BizarreEndResponse", &end);
        // Without a pick (or with an id we never handed out) the battle has no support.
        let st = call(
            "/bizarre/bizarre_start",
            json!({"stageId": sid, "teamNo": 1, "supportId": "someone"}),
        );
        assert_eq!(st["supportUserInfo"], json!({}));
        assert_complete("Jjs.BizarreStartResponse", &st);
        let end = call(
            "/bizarre/bizarre_end",
            json!({"stageId": sid, "result": 1, "starClearList": ""}),
        );
        assert_eq!(end["supportUserInfo"], json!({}), "no supporter: none");
        assert_eq!(end["clearRank"], 0, "a loss");
    }

    /// The wiki's stage rewards (docs/research/10 §Build 44): a tactical stage's first clear pays
    /// 1 Diamond (free Diamond Coins, item 10) in firstRewardList, the win that first completes
    /// the three missions pays the special reward (exact item-label matches only) in
    /// starRewardList, each once. The action chapter-final Diamond Coin (item id unresolved) and
    /// unmatched specials are not paid.
    #[test]
    fn first_clear_and_special_rewards_are_paid_once() {
        let dir = std::env::temp_dir().join(format!("jdr-rewards-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = Ctx::new(Settings::new(dir), false);
        let uuid = ctx.accounts.create(&[]).unwrap().uuid;
        let call = |path: &str, param: Value| {
            Value::Object(dispatch(&ctx, path, &env(&uuid, param)).0.unwrap())
        };
        let fight = |sid: &str, stars: &str| {
            call(
                "/bizarre/bizarre_start",
                json!({"stageId": sid, "teamNo": 1}),
            );
            call(
                "/bizarre/bizarre_end",
                json!({"stageId": sid, "result": 0, "starClearList": stars}),
            )
        };
        let shown = |set: &Value| -> Vec<(i64, i64)> {
            set["itemList"]
                .as_array()
                .unwrap()
                .iter()
                .map(|i| (i["itemId"].as_i64().unwrap(), i["count"].as_i64().unwrap()))
                .collect()
        };
        let wallet = |item: i64| {
            let p = ctx.accounts.get(&uuid).unwrap().unwrap();
            (p.stone_free, p.collection.item_count(item))
        };
        let tactical = || {
            crate::quests::chapters()
                .iter()
                .filter(|c| c.stage_type == 1 && c.category == crate::quests::STORY_CATEGORY)
                .flat_map(|c| c.stages.iter())
        };
        // The starting item stock is granted on the first visit: settle it before counting.
        call("/bizarre/bizarre_list", json!({"category": 1}));
        let mut matched = tactical().filter(|s| !s.special_rewards().is_empty());
        assert_eq!(
            tactical()
                .filter(|s| !s.special_rewards().is_empty())
                .count(),
            67
        );
        assert_eq!(
            tactical()
                .filter(|s| s.first_clear_rewards() == [(super::quests::DIAMOND_COIN_ITEM, 1)])
                .count(),
            170
        );

        // All three missions on the first clear: both windows, both credited.
        let s = matched.next().unwrap();
        let (item, n) = s.special_rewards()[0];
        assert!(crate::items::find(item).is_some());
        let (coins0, items0) = wallet(item);
        let end = fight(&s.stage_id, "1,2,10");
        assert_eq!(shown(&end["firstRewardList"]), [(10, 1)]);
        assert_eq!(shown(&end["starRewardList"]), [(item, n)]);
        assert_eq!(end["firstRewardList"]["itemList"][0]["icon"], "0010");
        crate::services::shapes::assert_complete("Jjs.BizarreEndResponse", &end);
        assert_eq!(wallet(item), (coins0 + 1, items0 + n));
        // A repeat clear pays neither.
        let end = fight(&s.stage_id, "1,2,10");
        assert!(shown(&end["firstRewardList"]).is_empty());
        assert!(shown(&end["starRewardList"]).is_empty());
        assert_eq!(end["firstRewardList"]["itemSetNum"], 0);
        assert_eq!(wallet(item), (coins0 + 1, items0 + n));

        // Two missions first: the Diamond only; the win that completes the three: the special.
        let s = matched.next().unwrap();
        let (item, n) = s.special_rewards()[0];
        let (coins0, items0) = wallet(item);
        let end = fight(&s.stage_id, "1,2");
        assert_eq!(shown(&end["firstRewardList"]), [(10, 1)]);
        assert!(shown(&end["starRewardList"]).is_empty());
        let end = fight(&s.stage_id, "10");
        assert!(shown(&end["firstRewardList"]).is_empty());
        assert_eq!(shown(&end["starRewardList"]), [(item, n)]);
        assert_eq!(wallet(item), (coins0 + 1, items0 + n));
        let end = fight(&s.stage_id, "1,2,10");
        assert!(shown(&end["starRewardList"]).is_empty());

        // A tactical stage whose special has no exact label: the Diamond only.
        let s = tactical()
            .find(|s| !s.rewards.special.is_empty() && s.special_rewards().is_empty())
            .unwrap();
        let end = fight(&s.stage_id, "1,2,10");
        assert_eq!(shown(&end["firstRewardList"]), [(10, 1)]);
        assert!(shown(&end["starRewardList"]).is_empty());

        // An action chapter-final stage: its Diamond Coin (two labels, no id) is not paid.
        let c = crate::quests::chapters()
            .iter()
            .find(|c| {
                c.stage_type == 0
                    && c.stages
                        .last()
                        .is_some_and(|s| !s.rewards.special.is_empty())
            })
            .unwrap();
        let s = c.stages.last().unwrap();
        assert!(s.special_rewards().is_empty() && s.first_clear_rewards().is_empty());
        let coins0 = wallet(0).0;
        let targets: Vec<String> = crate::quests::stage_mission_types(c, s)
            .iter()
            .map(|t| t.to_string())
            .collect();
        let end = fight(&s.stage_id, &targets.join(","));
        assert!(shown(&end["firstRewardList"]).is_empty());
        assert!(shown(&end["starRewardList"]).is_empty());
        assert_eq!(wallet(0).0, coins0);
    }

    #[test]
    fn a_win_records_the_missions_the_client_cleared() {
        let dir = std::env::temp_dir().join(format!("jdr-bizarre-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = Ctx::new(Settings::new(dir), false);
        let uuid = ctx.accounts.create(&[]).unwrap().uuid;
        let c = crate::quests::chapters()
            .iter()
            .find(|c| c.stage_type == 1)
            .unwrap();
        let sid = c.stages[0].stage_id.clone();
        let (r, _) = dispatch(
            &ctx,
            "/bizarre/bizarre_start",
            &env(&uuid, json!({"stageId": sid, "teamNo": 1})),
        );
        let r = r.unwrap();
        let stars = r["stageInfo"]["starList"].as_array().unwrap().clone();
        assert_eq!(stars.len(), 3);
        assert!(r["stageInfo"]["questTips"]["tipsTitleText"]
            .as_str()
            .unwrap()
            .starts_with("TipsTitle_"));
        let (r, _) = dispatch(
            &ctx,
            "/bizarre/bizarre_end",
            &env(
                &uuid,
                json!({"stageId": sid, "result": 0, "starClearList": "1,10,99"}),
            ),
        );
        assert_eq!(
            r.unwrap()["starClearList"],
            "1,10,99",
            "echoed for the result screen"
        );
        let p = ctx.accounts.get(&uuid).unwrap().unwrap();
        let done: Vec<i64> = p.progress.stars[&sid].iter().copied().collect();
        assert_eq!(done, [1, 10], "only mission types 1..16 are kept");

        // Action stages report QuestMissionClearType values (14, 7, 22, ...): kept up to 46.
        // The first action stage lists Gamerch's three (clear, all survive, use an SP skill).
        let c = crate::quests::chapters()
            .iter()
            .find(|c| c.stage_type == 0)
            .unwrap();
        let sid = c.stages[0].stage_id.clone();
        let (r, _) = dispatch(
            &ctx,
            "/bizarre/bizarre_start",
            &env(&uuid, json!({"stageId": sid, "teamNo": 1})),
        );
        let targets: Vec<i64> = r.unwrap()["stageInfo"]["starList"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["starTarget"].as_i64().unwrap())
            .collect();
        assert_eq!(targets, [14, 7, 22]);
        let (r, _) = dispatch(
            &ctx,
            "/bizarre/bizarre_end",
            &env(
                &uuid,
                json!({"stageId": sid, "result": 0, "starClearList": "7,22,47"}),
            ),
        );
        assert_eq!(r.unwrap()["starClearList"], "7,22,47", "echoed as is");
        let p = ctx.accounts.get(&uuid).unwrap().unwrap();
        let done: Vec<i64> = p.progress.stars[&sid].iter().copied().collect();
        assert_eq!(done, [7, 22], "47 NoContinue is outside the client's check");
        let (r, _) = dispatch(
            &ctx,
            "/bizarre/bizarre_start",
            &env(&uuid, json!({"stageId": sid, "teamNo": 1})),
        );
        let lit: Vec<i64> = r.unwrap()["stageInfo"]["starList"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x["clearFlg"].as_i64().unwrap())
            .collect();
        assert_eq!(
            lit,
            [0, 1, 1],
            "the next stage window lights the saved missions"
        );
    }

    fn no_nulls(v: &Value) -> bool {
        match v {
            Value::Null => false,
            Value::Array(a) => a.iter().all(no_nulls),
            Value::Object(o) => o.values().all(no_nulls),
            _ => true,
        }
    }

    #[test]
    fn daily_event_and_campaign_tiles_open_their_chapters() {
        let dir = std::env::temp_dir().join(format!("jdr-select-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = Ctx::new(Settings::new(dir), false);
        let uuid = ctx.accounts.create(&[]).unwrap().uuid;
        let (r, _) = dispatch(&ctx, "/bizarre/get_bizarre_select", &env(&uuid, json!({})));
        let r = r.unwrap();
        assert!(
            no_nulls(&Value::Object(r.clone())),
            "a null string crashes the screen"
        );
        let tiles = r["questList"].as_array().unwrap();
        let kinds: Vec<i64> = tiles
            .iter()
            .map(|q| q["bannerType"].as_i64().unwrap())
            .collect();
        assert_eq!(
            kinds.iter().filter(|k| **k == 2).count(),
            1,
            "one daily tile (today)"
        );
        assert!(kinds.contains(&1) && kinds.iter().filter(|k| **k == 3).count() >= 3);
        let camps = r["eventCampaignList"].as_array().unwrap();
        assert!(
            !camps.is_empty()
                && camps.iter().all(|c| c["bizarreHomeFlag"] == true
                    && c["htmlLink"].as_str().unwrap().starts_with('/'))
        );
        crate::services::shapes::assert_complete(
            "Jjs.BizarreSelectResponse",
            &Value::Object(r.clone()),
        );
        // The campaign banners follow the events (docs/research/25-events-raids.md §5), and their
        // pages name them in English.
        let ec: Vec<&Value> = camps
            .iter()
            .filter(|c| c["banner"].as_str().unwrap().starts_with("ec_"))
            .collect();
        assert!(ec.len() >= 3);
        let page = crate::web::page(ec[0]["htmlLink"].as_str().unwrap());
        let page = String::from_utf8(page.body).unwrap();
        assert!(!page.contains("EC_") && page.contains("Campaign"), "{page}");
        let tr = crate::l10n::Translations::embedded().unwrap();
        let label = |l: &str| {
            tr.english(&format!("text:ChapterName_JP:{l}")).is_some()
                || tr.english(&format!("text:StageText_JP:{l}")).is_some()
                || tr
                    .english(&format!("text:EventChapterName_JP:{l}"))
                    .is_some()
        };
        for q in tiles.iter().filter(|q| q["bannerType"] != 1) {
            let cat = q["category"].as_i64().unwrap();
            assert!(q["bannerFileName"].as_str().unwrap().len() > 3);
            let (l, _) = dispatch(
                &ctx,
                "/bizarre/bizarre_list",
                &env(&uuid, json!({"category": cat})),
            );
            let l = l.unwrap();
            let chapters = l["chapterList"].as_array().unwrap();
            assert!(
                !chapters.is_empty(),
                "an empty list shows an expired dialog ({cat})"
            );
            assert!(chapters.iter().all(|c| c["category"] == cat));
            if q["bannerType"] == 3 {
                assert_eq!(l["eventInfo"]["eventCampaignId"], q["eventMasterId"]);
                // Shop flag and collect type by kind (services/event.rs): exchange 1/2, point 0/1,
                // high score 0/4, high-score shop 1/5, quiz 0/2. Shop3 copies eventItemList, so
                // it is always a list; every string the screen reads is set.
                let info = &l["eventInfo"];
                let flags = (
                    info["eventShopFlg"].as_i64().unwrap(),
                    info["eventCollectType"].as_i64().unwrap(),
                );
                assert!(
                    [(1, 2), (0, 1), (0, 4), (1, 5), (0, 2)].contains(&flags),
                    "{flags:?}"
                );
                assert!(info["eventItemList"].is_array());
                crate::services::shapes::assert_complete(
                    "Jjs.BizarreListResponse",
                    &Value::Object(l.clone()),
                );
                assert!(
                    cat >= 13,
                    "event chapters return to Event Home only from 13 up"
                );
            }
            for c in chapters {
                assert!(label(c["name"].as_str().unwrap()), "{}", c["name"]);
                for s in c["stageList"].as_array().unwrap() {
                    assert!(label(s["stageId"].as_str().unwrap()), "{}", s["stageId"]);
                }
            }
            // The first stage plays like a story stage.
            let sid = chapters[0]["stageList"][0]["stageId"]
                .as_str()
                .unwrap()
                .to_string();
            let (s, _) = dispatch(
                &ctx,
                "/bizarre/bizarre_start",
                &env(&uuid, json!({"stageId": sid, "teamNo": 1})),
            );
            assert_eq!(
                s.unwrap()["stageInfo"]["starList"]
                    .as_array()
                    .unwrap()
                    .len(),
                3
            );
            let (e, _) = dispatch(
                &ctx,
                "/bizarre/bizarre_end",
                &env(
                    &uuid,
                    json!({"stageId": sid, "result": 0, "starClearList": "1"}),
                ),
            );
            assert!(e.is_ok());
        }
        // Story still lists only story chapters.
        let (l, _) = dispatch(
            &ctx,
            "/bizarre/bizarre_list",
            &env(&uuid, json!({"category": 1})),
        );
        assert!(l.unwrap()["chapterList"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["category"] == 1));
    }

    #[test]
    fn missions_count_clears_and_pay_out() {
        let dir = std::env::temp_dir().join(format!("jdr-missions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ctx = Ctx::new(Settings::new(dir), false);
        let uuid = ctx.accounts.create(&[]).unwrap().uuid;
        let call = |path: &str, param: Value| dispatch(&ctx, path, &env(&uuid, param)).0;
        let list = call("/trophy/trophy_list", json!({"allFlag": 0})).unwrap();
        let rows = list["trophyList"].as_array().unwrap().clone();
        assert!(!rows.is_empty());
        for r in &rows {
            // The row drawing throws on a missing list or an unparseable end date.
            for k in ["statueList", "mindList", "itemList"] {
                assert!(r["itemSetInfo"][k].is_array(), "{r}");
            }
            assert!(r["acEnd"].as_str().unwrap().len() == 19);
            let day = r["day"].as_i64().unwrap();
            assert!((0..=7).contains(&day));
        }
        let days: std::collections::BTreeSet<i64> = rows
            .iter()
            .map(|r| r["day"].as_i64().unwrap())
            .filter(|d| *d > 0)
            .collect();
        assert_eq!(days.len(), 1, "only today's dailies");
        let status = |l: &serde_json::Map<String, Value>, id: &str| {
            l["trophyList"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["achievementId"] == id)
                .unwrap()["status"]
                .as_i64()
                .unwrap()
        };
        assert_eq!(status(&list, "daily_0001"), 0);
        // Win a stage: a clear, its EXP and gold count.
        let c = crate::quests::chapters()
            .iter()
            .find(|c| c.stage_type == 1)
            .unwrap();
        let sid = c.stages[0].stage_id.clone();
        call(
            "/bizarre/bizarre_start",
            json!({"stageId": sid, "teamNo": 1}),
        )
        .unwrap();
        call(
            "/bizarre/bizarre_end",
            json!({"stageId": sid, "result": 0, "starClearList": ""}),
        )
        .unwrap();
        let list = call("/trophy/trophy_list", json!({"allFlag": 0})).unwrap();
        assert_eq!(status(&list, "daily_0001"), 1);
        assert_eq!(status(&list, "daily_0002"), 0);
        let badge = call("/info/get_menu_notify", json!({})).unwrap()["unopenedAchievement"]
            .as_i64()
            .unwrap();
        assert!(badge >= 1);
        // Claim one: status 2, the reward recorded; claiming it again pays nothing.
        let r = call(
            "/trophy/trophy_result_get",
            json!({"achievementId": "daily_0001"}),
        )
        .unwrap();
        assert_eq!(status(&r, "daily_0001"), 2);
        assert_eq!(r["popupFlg"], false);
        let r2 = call(
            "/trophy/trophy_result_get",
            json!({"achievementId": "daily_0001"}),
        )
        .unwrap();
        assert_eq!(r2["itemSetInfo"]["itemList"].as_array().unwrap().len(), 0);
        // Claim all: nothing claimable is left.
        let all = call("/trophy/get_all_trophy_result", json!({})).unwrap();
        assert!(all["trophyList"]
            .as_array()
            .unwrap()
            .iter()
            .all(|r| r["status"] != 1));
        assert_eq!(
            call("/info/get_menu_notify", json!({})).unwrap()["unopenedAchievement"],
            0
        );
    }
}
