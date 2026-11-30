# Findings H274

## User action for the archivist
435 files under `T/🧰️scripts/H219/tcA` are tracked in git (`git ls-files` = 435) and all of them are deleted in the tree (` D`). They are proof scratch of H219 and are not restored. Archivist: `git rm --cached -r` that folder (or commit the deletion) so the 435 ` D` lines leave every `git status` view; the only other tracked strays are the root `semio_plugin_instance_dispatch.long-type-*.txt` and the ☀️28 `stage-grant-record/tree` copy named in result-H268.

## Why the g1-server view is stale
The server's last view pass cost 471 s (`latency.tiers.view.lastMs`); the tier pacing waits 19x (verify) / 3x (demand 25 % duty) the cost afterwards, and a pass that long yields a view checkpoint stamped with its START (>60 s old, never "recent"). m16 (63 s pass) recovers on its own (checkpoint 8 s old at 16:20). The duty pacing is a deliberate design (tested: "a slow view stretches the spacing to nineteen times its duration"), I did not touch it. Cure for the cause: the 435 ` D` entries and 100+ untracked ticket files make `git status` slow on a loaded machine. With stage-view-verdict a slow or old view no longer matters for the verdict (view takes no part in `lagging`, a difference is only a `view` warning).
