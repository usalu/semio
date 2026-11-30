import sys
W,SP=sys.argv[1:3]
p=W+"/result-H318.md";s=open(p,encoding="utf8").read().split("\n")
s[0]="READY (typecheck passed in a land-style overlay; headroom closures file not completed, left to the train's gate): stage I "+SP+"/H308/stage-I (after K) and stage J "+SP+"/H315/stage-J (after I), proof tree "+SP+"/H315/cumJ. Gate check pending (train). Land order: B, D, F, G, H, K, I, J. Stage-I was edited in place at 22:3x (edge-refresh test fake now has `stamp`: one TS2741 fixed)."
s=[x for x in s if not x.startswith("## Measurements")]
s+=["## Read watch 21:34-22:58 (details W/read-watch.md)",
"- Runner 43336 (read 49134): the whole read was still in phase source.served after 92 min; facts verified 841640/841640 at ~21:41; projects 376/376 inferred by ~22:10; then a second wave of 48 projects (cold, 34 wanted from the fleet, 0 fetched) with cargo projects running up to 1525 s each (32/48 at 22:58); owners phase 446 of 5491 at 22:55 (~5 owners/min: not a record-based read, G/H/K not landed).",
"- RSS: parent 0.2-1.4 GB (grant 3072 MB, never breached). Tree 1.2-3.7 GB, peaks while 10-20 graph-farm-worker children run (270-490 MB each, booked 1536 MB each by the host gate: the farm is host-funded, children are not charged against the parent's grant by design, see farmHeldV1 `funded`). No grant breach, no fix staged. No restart of the read.",
"- Throttle: children admitted 1-2 at a time at first (capacity waits 'short by 6-1400 MB' behind cargo rPP_bK 3584 MB booking of pid 24443 and the host itself); 12-20 running later.",
"## Measurements after train B: NOT DONE (G, H, K not landed by 23:00: the train is blocked by the content store 507, H320/H324). Remaining: owners/min, survival across a test-only edit, seal time, `repo show projects` after an edit vs the H266 baseline, S/origins/{g1-m01,g1-m05,g1-m06,g1-m08}/ready.json graph reads.",
"## Handover",
"- Headroom closures file (live path 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/🟦️.ts): `zsh T/🧰️scripts/H315/fgate.sh <out.json> "+SP+"/H315/cumJ tests <list-file with that path>` once the store accepts writes, or on the coordinator after the whole read ended: `nice -n 10 bun T/🧰️scripts/H318/local-tests.ts "+SP+"/H315/cumJ <out.json> <that path>` (the first local run hit the file timeout at 1150 s on 'cache:storage-graph-processes remains active (shared)' while the whole read ran).",
"- Scripts T/🧰️scripts/H318/{watch.py, local-tc.ts, local-tests.ts, cycle.sh, final.py}. Read still running (runner 43336, log W/🗑️generated/H315/show1.err). Delete W/🗑️generated/H315 and H318 when done (proof overlay p2 already deleted)."]
open(p,"w",encoding="utf8").write("\n".join(s)+"\n")
