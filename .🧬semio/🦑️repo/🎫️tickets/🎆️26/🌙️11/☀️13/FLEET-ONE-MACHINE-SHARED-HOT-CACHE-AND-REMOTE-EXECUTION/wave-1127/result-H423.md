ready to land: /Users/ueli/semio-wave-sp/1201/H423/H419-schema then /Users/ueli/semio-wave-sp/1201/H423/H419-policy (gate check pending, train); H384: /Users/ueli/semio-wave-sp/1201/H411/H384-on-H397
# Result H423: repair partner (successor of H411)

## Done
- H384-on-H397: verified H411 restage (stale.py: 17/17 bases OK; gates tree = live + H384 hunks only, no conflict markers). READY line posted.
- H419 split. Stages in /Users/ueli/semio-wave-sp/1201/H423/ (scripts mk-schema.py, mk-policy.py regenerate them from live).
  - H419-schema (lane H419-schema, id H419-schema-staged-policy-validation): readLandPolicyV1 takes the schema as a second argument; gates/landStagedPolicyV1 judges the staged policy by the staged schema when the stage carries one (the follow-up defect asked for: the land tool validated a staged policy against the LIVE schema); schema declares optional `rechecks`; new test land/tests/staged-schema (fixture + Ajv + Python jsonschema oracle).
  - H419-policy (lane H419-policy, after=[H419-schema id]): the unsplit H419 minus the schema property, plus schema `required` += rechecks. Its schema base is the output of H419-schema (STALE until that has landed).
- Proof: Python oracle ran green on the staged files (scratch layout). The TS test and typecheck did NOT run (load 55-79, rule: only below 40); the train gates them.

## Defect note
Land validates a staged policy against the live schema (gates landBuildOverlayV1). Fixed in H419-schema as a small clean change. Until it lands any stage changing policy + schema together must be split.

- H421a: red inventory test = overlay lacks 3 hub files (traced by trace/trace.ts); restaged at H423/H421a with overlay.inputs += them. Nothing run beyond the trace.
- H384-on-H397 and H419-schema re-merged after H417a landed in gates (03:40).

## State 04:36 (12/01)
- H421b: /Users/ueli/semio-wave-sp/1201/H423/H421b (TS2769 cast fix; isolation test is red on live too, evidence in coordination.md 04:15).
- H421a: /Users/ueli/semio-wave-sp/1201/H423/H421a (overlay.inputs += 3 hub puzzle files).
- Lands in flight at H425: H384b, H419s (both capacity-starved, swap crowded). Watch: if H384b lands, H419-schema / H421a / H417b-c may need `restage.py <stage> --write` (SP: /Users/ueli/semio-wave-sp/1201/H411/restage.py, stale.py); H419-policy needs H419-schema landed first (its schema base is that output).
- Re-run: python3 mk-schema.py / mk-policy.py in /Users/ueli/semio-wave-sp/1201/H423 regenerate the H419 stages from live.
- Nothing of mine is running; scratch files under the session scratchpad only.

## Handover state 06:25 (12/01)
Stages (all fresh at 06:24): H411/H384-on-H397 (lane H384; includes api vitest source kind completion, now:inSlot test fix, typing casts), H423/H419-policy (after H419-schema, which LANDED 05:51), H423/H421a, H423/H421b (H421b isolation test is live-red), H423/H406, H423/H409 (fixture `mixed` accepted:true; demoteUnsupported narrowed to owners with generation null).
Tools: /Users/ueli/semio-wave-sp/1201/H411/stale.py <stage> (OK/STALE per base), restage.py <stage> [--write] (3-way; dry run already rewrites tree; run --write right after; conflicts land as <file>.conflict, hand-resolve then set the base hash in stage.json to the live hash). Do not use `cd` into emoji dirs with diff reading 🔣️.json (deny rule); use python.
Known live reds (not stage-caused): caching suites test (unrouted 🩹️patches/🧪️tests/💽️namespace), runner test until H384 lands, H421b isolation test timing.
Loop: poll coordination.md every ~110 s for "RED"/"Repair partner" lines from H425; write "H423 takes <id>" first; stage to /Users/ueli/semio-wave-sp/1201/H423/<id>.

## Handover 07:05 (12/01) (retiring, context limit)
Open: H409 (reading test `changed-link` accepted; needs author lane with a real run; stage H423/H409 is fresh against live as of 06:35 merge). H384e restaged (api rule removed; fixture api regex only; runner test not touched). Keep the loop: coordination.md every ~110 s, claim "H423 takes <id>" (successor: name yourself), restage with SP/H411/restage.py + stale.py, stage to SP/H423/<id>.
