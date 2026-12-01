#!/usr/bin/env python3
"""Action-battle leader and statue abilities (docs/research/30-action-battle.md §7) ->
server/content/action_abilities.json, plus the AF_* rows they need in affect_table and
affect_text_rule_table. Ids, enum names and numbers only: no wiki text goes into the output (a
statue's "left" lists the hold categories of the lines not served, never their text).

usage:
  python3 -I tools/content/build_action_abilities.py --wiki local/wiki-raw/gamerch/statues.json \
      --labels local/l10n/export-b33.tsv --server-statues server/content/statues.json \
      --research local/wiki-raw/research-b33/action/results.jsonl \
      --research local/wiki-raw/research-b43/assists/results.jsonl \
      --affect-table server/content/masterdata/affect_table.json \
      --rule-table server/content/masterdata/affect_text_rule_table.json \
      [--statue-research local/wiki-raw/research-v3/action_abilities/results.jsonl ...] \
      [--minds local/wiki-raw/gamerch/minds.json] \
      [--schema server/content/masterdata/schema.json] [--out server/content/action_abilities.json] \
      [--report <file.json>]

Run after build_leader_abilities.py and before build_assist_abilities.py (docs/CONTENT.md).

Sources and matching (as build_leader_abilities.py):
  --wiki       the Gamerch Wayback dump: each record's statue_id, when ABI_LEAD_NAME_<sid> exists in
               --labels and the statue is in --server-statues. A dump record takes precedence.
  --research   leader_ability records of the research pass taken from a live Gamerch statue page
               (confidence high or medium): the page leader name equals one ABI_LEAD_NAME JP label
               after NFKC and the URL title's ★rarity and 【type】 pick exactly one roster statue.
               3041_03 and 4000_23, held in Build 41 (RESEARCH_HELD), were released in Build 43
               (research-b43/assists re-read their live pages). Where two records match one statue,
               the higher confidence wins, else the first one read. A record with 'lv1' and
               'max' lists instead of 'effects' (research-b43) reads as 'line(MAX n)'.
  --statue-research  statue_ability records (StatueInfo.abilityList, the statue's own passive; the
               client applies it with source 2, ApplyStatueAbilityAffect 0xF17370): only the files
               given here are read (the v3 pack's publisher announcement for 4190_13). The record's
               name must equal the statue's ABI_STAT_NAME_<statueId> JP label after NFKC.
  --minds      the Gamerch Mind capture: the effect lines of the Minds in MIND_EXCEPTIONS only, as
               MindInfo.abilityInfo (ApplyEquipMindAbilityAffect 0xF17864, source 3, interpolated by the
               Mind level). The general Mind route stays held (docs/research/16); Build 46 serves Mind
               2017 alone (its 受けるダメージ+500.0% demerit and its 3回だけ barrier).
Each line goes through tools/content/action_vocab.py parse(): the condition prefix, the MAX forms
(Lv10 = the MAX when plausible, else Lv1; none = Lv1), the stat body and the hold rules (gold/EXP
have no client consumer; BARRIER and HP1 charges go to giveLimit; PER_STYPE is not traced; DoDoDo-mode DoDoDo charge has no label;
two conditions, extra text, a non-integer flat value, missing labels and bases without a consumer
are held). Two lines with the same (affectId, p1, p2) are summed. A statue with no served line is
not listed (the server sends {}).

Ids: abilityId LEAD_<sid> / STAT_<sid> / MIND_<mindId> and the AF_[COND_]STAT_OP affect ids are ours; abilityName is
the game's ABI_LEAD_NAME_<sid> / ABI_STAT_NAME_<sid> label. The server sends abilityLevel 1
(collection.rs ACTION_LEADER_LEVEL, statue_info).

The affect_table / affect_text_rule_table edit (action_vocab.append_affects, idempotent, shared with
build_assist_abilities.py) appends one row per AF_* id used here plus the ACTION_AFFECT targets
(the action twins of the tactical-only DTAF_* ids that inline assist rows carry), keeping every
existing row and its order. A rerun gives byte-identical files.
"""
import argparse, collections, importlib.util, json, os

# Minds served as action abilityInfo (Build 46, a single-Mind exception to the held route; v3 audit
# P9): 2017 「そこにシビれる！あこがれるゥ！」 (Gamerch ☆2 list, Wayback 20241110173914; screenshot
# v3_appliv_04 shows the same Lv1 +500.0%).
MIND_EXCEPTIONS = ('2017',)

_spec = importlib.util.spec_from_file_location(
    'action_vocab', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'action_vocab.py'))
V = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(V)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--wiki', required=True)
    ap.add_argument('--labels', required=True)
    ap.add_argument('--server-statues', required=True)
    ap.add_argument('--research', action='append', default=[])
    ap.add_argument('--statue-research', action='append', default=[])
    ap.add_argument('--minds')
    ap.add_argument('--affect-table', required=True)
    ap.add_argument('--rule-table', required=True)
    ap.add_argument('--schema', default='server/content/masterdata/schema.json')
    ap.add_argument('--out', default='server/content/action_abilities.json')
    ap.add_argument('--report')
    a = ap.parse_args()

    V.load_schema(a.schema)
    labels = V.load_labels(a.labels)
    V.check_labels(labels)
    alabels = V.affect_labels(labels)
    lead_jp = V.leader_names(labels)
    lead_keys = {k.rsplit('ABI_LEAD_NAME_', 1)[1] for k in labels if ':ABI_LEAD_NAME_' in k}
    srv = V.server_statues(a.server_statues)
    wiki = json.load(open(a.wiki, encoding='utf-8'))

    entries = []
    for s in wiki['statues']:
        src = s.get('source') or {}
        entries.append({'sid': s.get('statue_id'), 'lines': s.get('leader_ability_values') or [],
                        'source': {'kind': 'wayback', 'source': 'Gamerch ジョジョDR攻略Wiki (Wayback Machine)',
                                   'page': src.get('page_url', ''), 'capture': src.get('capture'),
                                   'accessed': src.get('accessed', '')}})
    held_research, found = set(), []
    for path in a.research:
        for line in open(path, encoding='utf-8'):
            r = json.loads(line)
            sid = V.match_leader_record(r, lead_jp, srv)
            if sid == 'held':
                held_research.add(r.get('statueId'))
                continue
            if sid:
                found.append((sid, r))
    # Two records for one statue (research-b33 and research-b43 of the same page): the higher
    # confidence first, else the order read; the first one listed is used.
    found = [x for _i, x in sorted(enumerate(found), key=lambda t: (-V.RANK[t[1][1]['confidence']], t[0]))]
    for sid, r in found:
        entries.append({'sid': sid, 'lines': V.leader_lines(r['value']),
                        'source': {'kind': 'research', 'source': 'Gamerch ジョジョDR攻略Wiki',
                                   'page': r['url'], 'accessed': r.get('accessed', '')}})

    cats, maxes, stats = collections.Counter(), collections.Counter(), collections.Counter()
    leaders, seen = [], set()
    for e in entries:
        sid = e['sid']
        if not sid or not e['lines'] or sid in seen:
            continue
        if sid not in lead_keys:
            stats['statue_no_label'] += 1
            continue
        if sid not in srv:
            stats['statue_not_in_roster'] += 1
            continue
        seen.add(sid)
        stats['statue_matched'] += 1
        params, left = [], []
        for line in e['lines']:
            cat, p = V.parse(line, alabels)
            cats[cat] += 1
            if p is None:
                left.append(cat)
                continue
            maxes[p['max']] += 1
            params.append(p)
        if not params:
            stats['statue_nothing_served'] += 1
            continue
        stats['statue_listed'] += 1
        stats['statue_listed_' + e['source']['kind']] += 1
        if not left:
            stats['statue_every_line_served'] += 1
        leaders.append({'statueId': sid, 'abilityId': 'LEAD_' + sid, 'abilityName': 'ABI_LEAD_NAME_' + sid,
                        'params': [V.content_param(p) for p in V.merge(params)],
                        'left': sorted(left), 'source': e['source']})
    leaders.sort(key=lambda x: x['statueId'])

    # Statue abilities (abilityList): only the --statue-research records, matched by name label.
    statues, scats = {}, collections.Counter()
    for path in a.statue_research:
        for line in open(path, encoding='utf-8'):
            r = json.loads(line)
            sid, v = r.get('statueId'), r.get('value') or {}
            if r.get('field') != 'statue_ability' or r.get('confidence') not in ('high', 'medium') \
                    or sid not in srv or not v.get('effects'):
                continue
            jp = labels.get('text:Ability_Statue_Name_JP:ABI_STAT_NAME_' + sid)
            if jp is None or V.norm(jp) != V.norm(v.get('name')):
                scats['name_mismatch'] += 1
                continue
            params, left = [], []
            for ln in v['effects']:
                cat, p = V.parse(ln, alabels)
                scats[cat] += 1
                if p is None:
                    left.append(cat)
                else:
                    params.append(p)
            if params:  # a later record for the same statue wins
                statues[sid] = {'statueId': sid, 'abilityId': 'STAT_' + sid, 'abilityName': 'ABI_STAT_NAME_' + sid,
                                'params': [V.content_param(p) for p in V.merge(params)], 'left': sorted(left),
                                'source': {'kind': 'research', 'source': r.get('sourceId') or 'research',
                                           'page': r['url'], 'accessed': r.get('accessed', ''),
                                           **({'published': r['published']} if r.get('published') else {})}}
    statues = [statues[k] for k in sorted(statues)]

    # Mind abilities (abilityInfo): only MIND_EXCEPTIONS, from the Gamerch Mind capture.
    minds, mcats = [], collections.Counter()
    if a.minds:
        for m in json.load(open(a.minds, encoding='utf-8')):
            mid = m.get('mind_id')
            if mid not in MIND_EXCEPTIONS:
                continue
            params, left = [], []
            for ef in m.get('effects') or []:
                cat, p = V.parse(ef.get('raw') or '', alabels)
                mcats[cat] += 1
                if p is None:
                    left.append(cat)
                else:
                    params.append(p)
            if params:
                src = m.get('source') or {}
                minds.append({'mindId': mid, 'abilityId': 'MIND_' + mid, 'abilityName': '',
                              'params': [V.content_param(p) for p in V.merge(params)], 'left': sorted(left),
                              'source': {'kind': 'wayback', 'source': 'Gamerch ジョジョDR攻略Wiki (Wayback Machine)',
                                         'page': src.get('wayback_url', ''), 'capture': src.get('capture'),
                                         'accessed': src.get('accessed', '')}})
        minds.sort(key=lambda x: x['mindId'])
    used = []
    for l in leaders + statues + minds:
        for p in l['params']:
            if p['affectId'] not in used:
                used.append(p['affectId'])
    report = {'stats': dict(sorted(stats.items())), 'lines': dict(sorted(cats.items())),
              'max': dict(sorted(maxes.items())), 'affect_ids': len(used),
              'statue_lines': dict(sorted(scats.items())),
              'mind_lines': dict(sorted(mcats.items())),
              'research_held': sorted(held_research)}

    research_pages = {'LEAD_' + l['statueId']: l['source']['page'] for l in leaders
                      if l['source']['kind'] == 'research'}
    accessed = max([l['source']['accessed'] for l in leaders if l['source']['kind'] == 'research'] or [''])
    doc = {
        'about': 'Action-battle leader abilities (StatueInfo.leaderAbilityInfo, docs/research/30-action-battle.md '
                 '§7): one entry per statue whose wiki leader ability has at least one line the action battle '
                 'reads. The server sends {abilityId, abilityLevel, abilityName, abilityParamList, isInit true} '
                 'with the params inline (paramListLv1_0..7 / paramListLv10_0..7 from lv1 / lv10). Units: p0 per '
                 'mille (N% x 10, xX as (X-1) x 1000, flat values as they are, SP uses as the count); p1 the tribe '
                 'or StatueType of a target; p2 seconds x 10, an HP threshold per mille or the holder tribe; the '
                 'BARRIER and HP1 charges are giveLimit (every slot 0). "statues": the statue abilities '
                 '(StatueInfo.abilityList, the same inline form) from the --statue-research records. '
                 '"minds": MindInfo.abilityInfo for the Minds in MIND_EXCEPTIONS (the same inline form, sent at '
                 'the Mind level) from the Gamerch Mind capture. '
                 '"left" lists the hold categories of the lines not served. Built by '
                 'tools/content/build_action_abilities.py.',
        'sources': [
            {'source': 'Gamerch ジョジョDR攻略Wiki (Wayback Machine snapshot)', 'page': V.GAMERCH,
             'accessed': wiki.get('meta', {}).get('accessed', ''),
             'note': 'leader numbers only; per-record archive URLs in local/wiki-raw/gamerch/statues.json'},
            {'source': 'Gamerch ジョジョDR攻略Wiki (live statue pages, research pass)', 'page': V.GAMERCH,
             'pages': research_pages, 'accessed': accessed,
             'note': 'research-b33/action and research-b43/assists leader_ability records: leader numbers only, '
                     'for statues the Wayback dump lacks'},
            *([{'source': 'publisher announcement (gamer.ne.jp), v3 research pack',
                'page': statues[0]['source']['page'],
                'accessed': max(x['source']['accessed'] for x in statues),
                'pages': {x['abilityId']: x['source']['page'] for x in statues},
                 'note': 'statue-ability numbers only (statues section); per-entry source ids and dates in each '
                         'entry'}] if statues else []),
            *([{'source': 'Gamerch ジョジョDR攻略Wiki (Wayback Machine snapshot)', 'page': minds[0]['source']['page'],
                'accessed': max(x['source']['accessed'] for x in minds),
                'pages': {x['abilityId']: x['source']['page'] for x in minds},
                'note': 'Mind effect numbers only (minds section; single-Mind exceptions, Build 46); the Lv1 '
                        'value of 2017 also on screenshot v3_appliv_04 of the v3 research pack'}] if minds else []),
            {'source': 'jdr-research', 'doc': 'docs/research/30-action-battle.md §7',
             'note': 'units, conditions and the leader path read in the 3.12.0 client'},
            {'source': 'jdr-default',
             'note': 'ability ids LEAD_<sid> / STAT_<sid> / MIND_<mindId> and affect ids AF_* are ours; Lv10 = Lv1 where the wiki gives no '
                     'usable MAX; abilityLevel 1'},
        ],
        'leaders': leaders,
        'statues': statues,
        'minds': minds,
        'report': report,
    }
    with open(a.out, 'w', encoding='utf-8') as f:
        f.write(V.dumps(doc))
    targets = [t for _d, t in V.ACTION_AFFECT]
    for t in targets:
        assert V.hold_of(t, alabels) is None, t
    added, radded = V.append_affects(used + targets, a.affect_table, a.rule_table)
    report['affect_rows_added'], report['rule_rows_added'] = added, radded
    print(json.dumps(report, indent=1))
    if a.report:
        with open(a.report, 'w', encoding='utf-8') as f:
            f.write(V.dumps(report))


if __name__ == '__main__':
    main()
