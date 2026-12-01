#!/usr/bin/env python3
"""Build server/content/masterdata/skill_data_table.json: the classic (action-mode) skill rows the
client shows on classic skill tabs and in the dictionary (docs/research/12 §3). One row per
`SKILL_NAME_<X>` label key in the player's l10n export (DUMMY keys skipped): the name and text
fields are label keys (the client looks them up); type, button, cool-down and rates are ours.
Only label keys and numbers are written.

usage: python3 -I tools/content/build_skill_table.py --export local/l10n/work.tsv \
          --out server/content/masterdata/skill_data_table.json

From Build 46 a skill Mind's cool-down comes from the Gamerch Mind lists (local/wiki-raw/gamerch/
minds.json `skill_cooldown`, whole seconds, full-width digits normalised) through the Mind's skill id
in server/content/mind_skills.json. A statue slot's printed cool-down still wins over it; a
jdr-default cool-down does not. Uses and rates stay ours (docs/research/16 §Mind skills).
"""
import argparse
import json
import re
import unicodedata

ap = argparse.ArgumentParser()
ap.add_argument("--export", required=True)
ap.add_argument("--out", required=True)
ap.add_argument("--action", default="server/content/action_skills.json",
                help="action_skills.json (build_action_skills.py): which ids are skills, SP skills and finishers")
ap.add_argument("--minds", default="local/wiki-raw/gamerch/minds.json",
                help="Gamerch Mind capture (skill_cooldown per skill Mind)")
ap.add_argument("--mind-skills", default="server/content/mind_skills.json",
                help="mind_skills.json: mindId -> skill id")
a = ap.parse_args()
keys = set()
for line in open(a.export, encoding="utf-8"):
    k = line.split("\t", 1)[0].split(":")[-1]
    keys.add(k)
# Roles from the action-battle skill lists (Build 33): a skill (type 2), an SP skill (type 3, uses)
# or a finisher (type 3); the wiki's cool-downs and uses where given, else ours (skill 5 s, SP 3 s
# with 3 uses, finisher 10 s with 2 uses: the most common values on the Gamerch pages).
role = {}
printed = set()  # ids whose role cool-down is printed on a statue page (not a jdr-default)
try:
    recs = list(json.load(open(a.action))["statues"].values())
    # Wiki-matched slots first: their roles win over the tactical fallbacks of other variants. A
    # slot marked "from": "jdr-default" (a research-b43 kit slot the wikis leave out, Build 43) is a
    # fallback even when the wiki gives its cool-down.
    pairs = [(rec, slot, kind, cool, uses) for rec in recs
             for slot, kind, cool, uses in (("skill", 2, 5, 0), ("sp", 3, 3, 3), ("finisher", 3, 10, 2))]
    # Within each group a slot with the wiki's cool-down comes first (a Build 43 Gamerch name with no
    # cool-down does not hide another statue's printed one for the same id).
    pairs.sort(key=lambda t: (t[0].get("source", {}).get("source") == "jdr-default"
                              or (t[0].get(t[1]) or {}).get("from") == "jdr-default",
                              "cooldown" not in (t[0].get(t[1]) or {})))
    for rec, slot, kind, cool, uses in pairs:
        x = rec.get(slot)
        if x and x["id"] not in role:
            role[x["id"]] = (kind, x.get("cooldown", cool), x.get("uses", uses), 1 if kind == 2 else 4)
            if "cooldown" in x:
                printed.add(x["id"])
except FileNotFoundError:
    pass
# Skill Minds: the Gamerch cool-down by skill id (Build 46). Every Mind sharing a skill id prints
# the same value in the capture; a conflict would stop the build.
mind_cool, mind_accessed = {}, ""
try:
    skill_of = {m["mindId"]: m["skill"]["id"] for m in json.load(open(a.mind_skills))["minds"]}
    for m in json.load(open(a.minds, encoding="utf-8")):
        cd, sid = m.get("skill_cooldown"), skill_of.get(m.get("mind_id"))
        if cd is None or sid is None:
            continue
        v = int(unicodedata.normalize("NFKC", cd))
        mind_accessed = max(mind_accessed, (m.get("supplement_source") or m.get("source") or {}).get("accessed", ""))
        assert mind_cool.setdefault(sid, v) == v, (sid, mind_cool[sid], v)
except FileNotFoundError:
    pass
rows = []
for k in sorted(keys):
    m = re.fullmatch(r"SKILL_NAME_(\d{3}_\d{2}(?:_\d{2})?)", k)
    if not m:
        continue
    x = m.group(1)
    nn = int(x.split("_")[1])
    # 99 = the basic attack (combo); odd = normal skill; even = special (our pairing, see §3).
    kind = 1 if nn == 99 else 2 if nn % 2 else 3
    cool, uses = {1: (0, 0), 2: (5, 0), 3: (10, 2)}[kind]
    button = 1
    if f"SKILL_{x}" in role:
        kind, cool, uses, button = role[f"SKILL_{x}"]
    if f"SKILL_{x}" in mind_cool and f"SKILL_{x}" not in printed:
        cool = mind_cool[f"SKILL_{x}"]
    rows.append({
        "skillId": f"SKILL_{x}", "skillName": k,
        "skillProfileText": f"SKILL_TEXT_{x}" if f"SKILL_TEXT_{x}" in keys else "",
        "skillType": kind, "bottunType": button, "coolDownTime": cool, "limitCount": uses,
        "skillRateLv01": 100, "skillRateLv10": 150, "pvpSkillRateLv01": 100, "pvpSkillRateLv10": 150,
        "skillParamList": [],
    })
doc = {
    "asset": "skill_data_table",
    "about": "Classic (action-mode) skill rows: one per SKILL_NAME_<X> label key in the player's files. The tactical battle does not read this table; classic skill tabs, the dictionary and the old action battle do. Name and text are label keys; numbers are ours.",
    "sources": [
        {"source": "jdr-research", "doc": "docs/research/12-master-data-fill.md §3", "note": "ids and label keys from the player's text tables (SKILL_NAME_/SKILL_TEXT_ keys)"},
        {"source": "jdr-research", "doc": "docs/research/30-action-battle.md", "note": "skill, SP skill and finisher roles and their cool-downs/uses from server/content/action_skills.json (Gamerch statue pages where matched, from Build 43 also ShoutWiki cool-downs and uses; other finishers are the label at the statue's retail SP-cinematic entry, action_cinematics.json)"},
        *([{"source": "Gamerch ジョジョDR攻略Wiki (Wayback)", "page": "https://web.archive.org/web/20241110180500/https://jojodr.gamerch.com/%E2%98%864", "accessed": mind_accessed, "note": "skill Mind cool-downs (クールタイム, whole seconds) from the Mind list pages as captured in local/wiki-raw/gamerch/minds.json skill_cooldown, by the Mind's skill id in mind_skills.json (Build 46; a statue page's printed cool-down wins); action era"}] if mind_cool else []),
        {"source": "jdr-default", "note": "ids in no statue's action skills: type by number (99 attack, odd normal, even special); rates; cool-downs and uses where the wiki gives none"},
    ],
    "data": {"paramList": rows},
}
json.dump(doc, open(a.out, "w"), indent=1)
open(a.out, "a").write("\n")
print(len(rows), "skill rows")
