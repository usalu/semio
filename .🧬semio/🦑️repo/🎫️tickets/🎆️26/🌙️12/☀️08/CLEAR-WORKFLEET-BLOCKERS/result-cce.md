# Result CCE (12/12 07:1x): capacity-command E0502

## Done
- `semio-framework-repo-capacity-command` `📋️status/🦀️.rs`: the `all` closure borrows `snapshot` immutably; `deadlocks` was computed after `snapshot["queue"]` was assigned (E0502). Now `deadlocks` is computed into a local before the first `snapshot[..]` assignment, then `queue` and `deadlocks` are assigned. Pure reorder.
- `semio-framework-replica-engine` engine/🦀️.rs: HEL already fixed the 799 shape (`let own = self.settings.origin.clone();` at line 798, file 06:55); not touched by me.

## Verified-by
- `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-capacity-command --tests`: Finished, exit 0 (warnings only).
- `... check -p semio-framework-repo-cli`: Finished (lib, warnings only).

## Not done
- Replica-engine `--test scenarios` currently fails with 9 errors (e.g. E0624 `fold` is private); peer/HEL/LOO area, not touched.
