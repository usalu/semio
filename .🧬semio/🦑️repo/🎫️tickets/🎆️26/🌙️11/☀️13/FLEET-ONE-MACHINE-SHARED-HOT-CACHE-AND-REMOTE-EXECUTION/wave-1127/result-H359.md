ready to land: n/a (train B result, lane H359; successor of H329). Final state 12:50 (11/30).

Tools (MY = scratchpad of the session): MY/H359/run.sh <id> <stage> (repo land --rebase via nohup), g.sh <id> (gate status), conf.py (git merge-file markers of stale bases into MY/<lane>/confN.txt), setm.py (install a hand-merged file and rebase stage.json), fix.py (drop non-schema keys, set title), remerge.py of H329. Logs: MY/H359/log/land-<id>.txt (the wave folder 🗑️generated/ was swept at ~11:15 and took the first logs; a few kept copies were lost).

LANDED by H359
| stage | rollback id | repairs in the stage |
|---|---|---|
| H340/stage | stage-H340-crate-limits-20261130T072819-49051c | 3 bases merged; admission/🟦️.ts export line merged by hand |
| H366/stage | stage-H366-short-sandbox-root-20261130T085620-68edcd | none |
| H368/live | H368-live-typecheck-20261130T091305-bec092 | none (live typecheck fix) |
| H332 (MY/H364/H332) | stage-H332-frozen-inputs-20261130T082331-3c7db4 | none |
| H345/stage | stage-H345-ready-beat-at-entry-20261130T091604-a4ac7b | title 344->191; schema Texts += status-invalid en/de; retried 4x (infra: capacity-grant timeouts, local-run flake) |
| H346/stage | stage-H346-bootstrap-refusal-reruns-native-20261130T092549-acf212 | title shortened, base merged on H345 |
| H333 (MY/H356/H333) | stage-H333-single-flight-priority-retry-20261130T092832-e8794a | lane field agent->H333 (overlay clash), help fixture conflict hand-merged |
| H360/tools | stage-tools-provider-missing-20261130T094558-7a9a70 | ready/🟦️.ts re-derived on live by re-running H360's edit-tools.py (stage had no base copy) |
| graph I (MY/H356/I) | stage-I-20261130T100516-1e36f2 | none (first try: load-sensitive heap test red, retry green) |
| graph J (MY/H356/J) | stage-J-20261130T101702-034cfd | none |
| H337/wire | stage-H337-fleet-wiring-20261130T105013-fecf60 | 3 bases merged, 'after' dropped |

REDs (all logged in coordination.md)
- H341: Rust gate blast radius 4345 > 400 dependents (+ tests infra); stage rebased (schema 3-way merged, 'note' removed).
- H331: Rust blast radius 3313 > 400 + 2 failing caller tests (os plugin testing caller).
- H347: 4 semantic conflicts left (MY/H347/conf1..4.txt), 21 bases merged clean, 'after'/'notes' dropped.
- H335: 2 bases without base copy (restage). H338: conflicts script.ts/key (peers landed H338 at ~11:06 themselves).
- H349: 5 conflicting bases (H356 restaged it in two parts; proof entry/verbs table pending H361).
- H344: tests 'Short test sandbox root required' (4 stage-touched memory tests) after H366.
- H336 (MY/H364/H336): all gates green except live-red typecheck (fixed by H368) and a stale ready/🟦️.ts base; H374 took over its landing.
- H343: not run (after H331).
- H288/stage-observed: try 1 (Rust gate ran 55 min actively, then ended without landing, log swept); try 2 ENOSPC building the overlay on the cas volume (96 % full, 3.4 GiB free; stale H285 overlay in ~/.cache/semio/cas/l/3f08). Retry after cas space is freed: MY/H359/run.sh H288b <SP>/H288/stage-observed (0 stale bases). H334/stage (667 bases, 219 shared with H288, Cargo.lock base 3-way clean via remerge) waits behind it.

Not done: H288, H334, H331/H343, H341, H347, H335, H349, H344 (see REDs); H371/H336 were taken by H374.
