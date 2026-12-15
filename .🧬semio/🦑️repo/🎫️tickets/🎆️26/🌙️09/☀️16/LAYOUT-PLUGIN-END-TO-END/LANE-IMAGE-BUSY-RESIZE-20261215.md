# Lane image creation fails with "still attached or held ... not resized"

## Symptom
`[repo cargo] no room for the image of the new lane pXXXXXX yet (Image .../fixed.dmg is still attached or held by another process after 120 s; it was not resized / Image file is busy)`, a new lane id on every attempt, and finally "could not be created for 1870 s ... giving up".

## Root cause
No process held the image. A new lane image is created small (`hdiutil create` at the initial extent) and then stretched with `hdiutil resize`. Before the resize, `waitNativeImageBackingFreeV1` asks `createNativeImageBackingProbeV1(...).held()`: `hdiutil info` lists the image, then `lsof -F pc -- <image>`. lsof answers status 1 with no output when nobody holds the file, so the probe must read that as free. It recognises the status by the text ` exited with status 1 signal null` in the thrown error (the format of `captureOwnedCommandV1`, the format `nativeImageDetachBusyV1` and `nativeImageGrowRetryV1` also parse).

The lane pool (`unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`, `laneImagePortsV1`) built its own `execFile` runner whose errors read `<program> <args>: <stderr or message>` and carried no status. The probe failed closed on every lsof status 1, so every freshly created image counted as held until the 120 s deadline, then the lane directory was removed and a new lane id was tried. The same wrong format also disabled the status-16 busy retry of detaches and the status-35 retry of resize in lane images.

Reproduced with the real lifecycle against a throwaway lane (`🗑️generated/lane-probe/probe.ts`): with the owned runner the image is created, resized to 32 GiB and `held` is false. No Spotlight, fseventsd or diskimages-helper holder was involved (a fresh image from `hdiutil create` is detached and unlisted).

## Fix
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts`: new `nativeImageCommandFailureV1` (the closed failure format, one place) and `createNativeImageExecRunnerV1` (bounded, abortable `execFile` runner using it).
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts`: the lane runner is now `createNativeImageExecRunnerV1(...)`; the inline `execFile` lambda and its import are gone.
- Tests in `.../🍎️image/🔁️detach/🧪️tests/🟦️.ts`: the runner fails in the closed format (status 1, status 16 busy, signal kill), and a real `lsof` over an unheld file counts as free through the probe with the system runner.

No image was detached or deleted, the running Layout dev server was not touched. Not changed on purpose: creating at full size (the sparse initial extent plus a resize stays, the resize was never the problem).

## Results
- `repo test-file .../🔁️detach/🧪️tests/🟦️.ts --language=en`: 23 pass, 0 fail.
- Lane image tests (`unit-cache/🧵️lane/🏊️pool/🧩️image/🧪️tests/🟦️.ts`): 26 pass, 0 fail.
- `🍎️image/🧩️shard/🧪️tests/🟦️.ts`: did not finish within its 300 s running budget (420 s, twice; it sat on the shared bun runtime for minutes). The shard code is untouched and the change only adds exports, so this is not attributed to the fix, but it is not verified green either.
- The running dev server keeps its old code; the fix applies to the next `repo` start.
