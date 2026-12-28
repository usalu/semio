"""🗂️ Splits the open blockers filed by people and agents by the session that owns the area (first matching rule), newest and heaviest first. Output: 🗑️generated/owner-<name>.json."""
import json,re,os,time,collections
H=os.path.dirname(os.path.abspath(__file__)); R=json.load(open(f"{H}/🗑️generated/open.json")); R=R.get("blockers",R); now=time.time()*1000
RULES=[("remote-cache-exec",r"remote.?cache|cache server|\bCAS\b|remote.?exec|scheduler|offload|unit.?cache|503|content store|relay|upload"),
("fast-landings",r"\bland(ing|s|ed)?\b|repo land|stage (test|typecheck|gate)|test-file|testfile|no-cut|suite|baseline|flaky|sealed graph|project graph"),
("change-sets",r"replica|overwr|unpublish|publish|lost (edit|work|update)|rebaseline|sync|half.?(applied|arrived)|missing half|stale content|reverted"),
("worker-readiness",r"readiness|sealed (tool|snapshot)|promot|stage (native|dependencies|tools|workspace)|repo-mcp|install|mcp|consent|permission|TCC|launchd|holds?\b|service|mesh|enrol"),
("lean-builds",r"memory|disk|GiB|swap|image|capacity|warden|headroom|crate|cargo|rustc|typecheck|wasm|link|node_modules|bundle|dependen|lock ?file")]
out=collections.defaultdict(list)
for r in R:
    if r["reporters"]==["fleet-readiness"]: continue
    t=f"{r['summary']} {r.get('area','')}"; o=next((n for n,p in RULES if re.search(p,t,re.I)),"other"); out[o].append(r)
for o,L in out.items():
    L.sort(key=lambda r:-r["score"]); json.dump(L,open(f"{H}/🗑️generated/owner-{o}.json","w"),ensure_ascii=False,indent=1)
    old=[r for r in L if now-r["lastAt"]>48*36e5]; print(f"{o}: {len(L)}, last 48 h {len(L)-len(old)}, older {len(old)}, score {sum(r['score'] for r in L):.0f}")
    for r in L[:5]: print("   ",r["id"],round(r["score"]),r["confirmations"],r["summary"][:140])
