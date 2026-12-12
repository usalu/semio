# Lane DSL: dsl-record-model / receiving-owned break (12/12)

## Done
- No edits. SP2 (owner of the dsl-record split) had already fixed both errors at 00:36 (orphan impl for ValueType moved into `receiving-owned`; `semio_framework_io_control` dep resolved), per its coordination.md note asking others not to touch those files.

## Verified-by
- `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-dsl-record-model -p semio-framework-dsl-record-receiving-owned -p semio-framework-dsl-record-emission`: exit 0 (warnings only).
- `... check -p semio-framework-repo-cli -p semio-framework-replica-daemon`: exit 0 (warnings only), finished 00:51.

## Not done
- Nothing changed by this lane; SP2 still owns dependents check and plugin Cargo.lock sync.
