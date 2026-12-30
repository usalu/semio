# Exporting a retained release component model

`repo run workspace:components --output=stream --configuration=release -- export-model <plugin-id> <crate-path> <existing-output-parent>` uses the ordinary model reader on the existing registered release target. The authoring route also accepts `repo components export-model` once the native CLI generation is rebuilt. The reader receives the actual invocation and lease control and selects the ordinary release model. No retained-cut claim is required for a model published in the ordinary store.

The export consumes the exact validated file roster from the held model. It verifies the model before and after the bounded copy, copies only direct regular files, writes exclusively into a private `model-*` directory under the physical parent, and writes its canonical head last. It returns JSON containing the directory and generation after reader settlement. It removes its private directory on failure. Files are copied in cancellable 1 MiB chunks and prospective paths are checked against 256 UTF-16 units.

The neutral fixture covered exact head and files, recheck while held, post-copy failure cleanup and symlink refusal. Red `20261230T075836106Z-94378-mqs8wo`. Bun green `20261230T075954027Z-34828-oxdq9c`. Independent Node runtime green `20261230T080010688Z-42345-ulki2c`. Production file hashes and path checks are recorded in `20261230T080011065Z-42344-f5q6bk`. No real model export, build, or publication was run in this implementation pass.

## Direct root capability admission

The first direct root export reached `ComponentsScript` and refused with `Original native caller capabilities required`. The root fresh-birth classifier declared existing describe, iterate and profile operations without declaring the new export. It now classifies only `components export-model` with exactly three positional nonflag operands and explicit `SEMIO_BUILD_MODE=release`. It reuses the existing Components bootstrap issuer. The component model owner still validates the underlying intent, and the received-Original branch is unchanged.

Run `SEMIO_BUILD_MODE=release repo './📜️script.ts' components export-model <plugin-id> <crate-path> <existing-output-parent>` for the direct route. The neutral fixture checks the valid release request, absent and prototype mode, missing parent, extra arguments, and a flag used as a path. The focused classifier and independently computed SQLite law first failed in `20261230T080225502Z-6087-4apvnz` and passed all 18 assertions in `20261230T080237728Z-12757-rj6ywq`. The pre-existing broader birth suite hit a separate `withScriptInvocationCapacityV1 is not defined` in its synthetic script harness `20261230T080213084Z-669-lghcgs`, so that suite was not used as a passing verification. No real model route was dispatched in this follow-up.

## Root birth harness repair

The existing broader birth witness extracted the actual root entry function into a synthetic closure. Its injected ports omitted the capacity wrapper referenced by that entry function. The synthetic wrapper now explicitly checks the same invocation object, environment, pending grant, and service option. Dispatch runs inside one capacity scope on fresh birth and inside two on the received path. Both close after dispatch. The existing independent SQLite classification and Original-identity assertions still run.

The broader suite reproduced the missing binding in `20261230T081915449Z-77756-xlvjpi` and passed both tests with 702 assertions in `20261230T081932302Z-85120-chx5kw`. Only the birth test harness changed. No build or actual grant was requested.
