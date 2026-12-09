# Lane worker-w: g1-m19 .NET provisioning, g1-m05 Windows native

## g1-m19 (macOS): ".NET SDK provisioning failed"

### Cause
Not the download, architecture, installer, permissions or pinned version. The log (`ready-log-native-failed.txt`, 12:55Z) shows `sed: /Users/ueli/Documents/semio/global.json: No such file or directory` and "No SDK version pinned". `global.json` was absent from m19's checkout when the stage ran (the same half-materialised-tree class as the 12-08 source-tree-deletion incident; the file is on disk again, mtime 08:15 local, pin `8.0.421`). `dotnet_sdk_pin` swallowed the missing file into an empty pin, and the generic final message ("install the SDK version pinned in global.json") sent the reader to the wrong cause. Download, architecture, `DOTNET_ROOT` and the installer were never reached. Every one of the 15 attempts failed in 25 ms for the same reason (`ready-timings.json`).
m19 is arm64 macOS, 16 GB, calm memory; nothing there contributed.

### Fix (`🥾️bootstrap/🐚️.sh`, `🔵️.ps1`)
- `dotnet_sdk_pin` checks `-r global.json` first, so no raw `sed:` noise.
- `ensure_dotnet` distinguishes a missing/unreadable `global.json` ("source tree incomplete or still replicating; the supervisor retries once it exists") from an empty pin.
- The pinned `dotnet-install` run is retried (`SEMIO_DOTNET_ATTEMPTS`, default 3; backoff `SEMIO_DOTNET_BACKOFF`, default 5 s x attempt) and each failed attempt logs the SDK version, `uname -m` and the install dir, so the next failure names its real cause (download, arch, permissions).
- Windows mirror: `Install-PinnedDotnetSdk` throws a named error for a missing `global.json` or empty pin, retries the installer 3 times with backoff and logs exit code, `PROCESSOR_ARCHITECTURE` and install dir. Statically reviewed only (no PowerShell here).
Next retry on m19 succeeds by itself: `global.json` exists now.

### Tests (`🥾️bootstrap/🧪️tests/🧰️toolchain/🟦️.ts`)
- missing `global.json` gives the new diagnosis, no `sed:` line, never reaches `pin_row`;
- installer retried: succeeds on attempt 3 and logs attempt 2 failure with arch; exhausted after exactly 3 attempts and fails.
Run: `SEMIO_LANGUAGE=en repo test-file .../🧰️toolchain/🟦️.ts` -> 49 pass, 14 skip, 0 fail (64 s).

## g1-m05 (Windows): "Command failed ... repo-mcp:install"

### Real error
The wrapper line is only the `.ps1` `throw` around the failing child. Underlying errors in `ready-log-native-failed.txt` (14:13Z):
`repo.exe dependencies ensure` -> `SyntaxError: Export named 'isSqliteBusyV1' not found in module 'C:\semio\...\⚙️runtime\🗃️sqlite\🟦️.ts'`. Earlier (03:01Z) it was `"refuseBuildV1" has already been declared`. The `service-failure-*.txt` files are old (11-20 .. 12-05) and unrelated.

### Cause
Same as prov-n: m05's checkout is half-replicated. Callers of the new shared SQLite helper (lane sqlite-l, files written 12:31Z) arrived while the barrel `📦️packages/.../🗃️sqlite/🟦️.ts` on m05 is still the old version. `attest.json`: `queue.incoming` 65 611 at 14:16Z (draining about 2 000/min, 62 565 at 14:17Z), `applyMs.p50` 171 s. The current repo source is consistent (barrel exports `isSqliteBusyV1` on line 3).
prov-n's `replica-catching-up` gate is in the repo, but m05's ready supervisor (pid 21248) still runs the old code (`sidecar-code.json`: ready running `96f83cf13409`, disk `25a5c21d6a37`, `current:false` since 14:08Z), so the old supervisor kept launching native every tree change. The failure is already classified `source-transient` (ready.json `refusal.code`), so it retries at the next tree change and will self-heal when the queue drains or the supervisor restarts onto the gate.

### Code change
No further defect in the stage: the classification was already right. I pinned it with a test so the exact Windows line stays covered: `🚦️ready/🧪️tests/🧱️source-transient/🟦️.ts` gets two cases (the m05 `Export named ... not found in module 'C:\semio\...'` line is `source-transient` with root `C:\semio`; the same error for a foreign path is not).

### Not verifiable here
- Windows `.ps1` changes and m05 behaviour after the backlog drains: statically reviewed, not run.
- Whether the old m05 ready supervisor restarts onto the gating code before the queue drains: needs a look at m05 in about 30 min (`ready.json` should show `replica-catching-up` or `ready`).

## Files changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🧪️tests/🧰️toolchain/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧱️source-transient/🟦️.ts`

# Follow-up: g1-m19 `native` fails with `failed build.sealed.no-coherent-authenticated-partition-group-is-available {}`

## 1. The raw key (rendering gap)
`refuseBuildV1` raises a `RepoError` whose `message` is the machine line `code key {values}`. Only the CLI boundary renders it. The sealed start (`🏛️sealed/🚦️trampoline`, `✅️verification/🏃️promote`) is a boundary of its own (it runs before any command) but printed `String(error.message)` in 7 places, so the person saw `failed build.sealed.… {}`.
Fix: new `sealedErrorTextV1(error, languages)` in `🏛️sealed/🟦️.ts` (renders refusals from their catalog per selected language via `errorTextV1`, other failures keep their message); the 7 raw `.message` prints in the trampoline and the promote verifier use it, and the `promoter` reason is rendered the same way.
Test: `🏛️sealed/🧪️tests/🚨️refusal-text/🟦️.ts` (2 pass): en, de, both languages, no `build.sealed` in the output, plain errors unchanged. `repo test-file`: passed.

## 2. Real cause
The m19 log shows the line before the refusal: `No sealed snapshot exists yet and the live tree cannot be promoted: (capture):0:0 Cannot find package 'typescript' imported from …/💻️os/…/🧬️jco-module-rewrites (importer chain …)`. The "no coherent group" error is only the consequence: promotion of the door failed, so no partition group could ever be built.
Mechanism: a fresh worker has no `node_modules` at the moment its very first sealed command (`repo dependencies ensure`, which installs them) starts. The promotion captures with `installed:true`; any bare import of an uninstalled package that the capture meets is fatal (`refuse` with importer chain). `🏛️sealed/🧪️tests/🌱️self-heal` already specifies the intended design: "a capture without any installed package admits what is only loaded lazily as absent (`installed:<pkg>@absent`), an eagerly loaded one still refuses", but nothing implemented the `@absent` admission (grep finds no producer), and the module chain that the capture follows from the declared computed-site roots (here `store/packaging/provider` -> … -> `jco-module-rewrites`, a lazily used compiler-toolchain file) is exactly such a lazy module.
Reproduction (scratch, `🗑️generated/worker-w/cap2.ts`): `Bun mock` of `runtimeResolveV1` that fails every package under `node_modules`, `captureNxAuthorizerSourcesV1(root, door entry, {installed:true})`. Before: refusal with the m19 chain. After: `ok`.
Why not fetch or adopt from fleet/server: that path exists for already-built snapshots (`collect --what=implementation`) but needs a reachable peer image; a worker must also bootstrap alone, and building its own snapshot from the live tree is the documented first-run path. The defect was that the self-built snapshot could not be captured before dependencies exist.

## 3. Fix (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`)
- An uninstalled package import found in `installed` mode is no longer fatal at the miss: it records the refusal (same text, importer chain) and an observation `{kind:"package", candidate:null}` (the memo replay already treats such an observation as stale as soon as the package resolves, so the next capture after installation redoes it).
- After the walk, eager reachability is computed from the entry over non-dynamic edges (every `import()` edge is lazy; declared companions are lazy roots). A miss in an eager file still throws the original refusal; misses in lazy-only files are admitted as `installed:<pkg>@absent`. Edge recording is a small `edge()` helper at the two child push sites.
Effect: the first run on a fresh machine captures and promotes the door without any installed package, runs `dependencies ensure`, and the next promotion sees the packages (observation invalidated) and seals the real marks.

## 4. Tests / verification
- `🌱️self-heal/🔣️.json`: 3 new cases with an unresolvable fixture package name (`lazy-absent-package-is-admitted`, `eager-absent-package-refuses`, `static-edge-from-lazy-module-makes-absent-package-eager`). Existing `lazy-miss-is-admitted` uses `typescript`, which Bun resolves from its global cache on this host, so it cannot test absence here (it failed before my change for that reason: environment, not this change).
- Executed by hand through the capture API (`🗑️generated/worker-w/cases.ts`): lazy case captured with `installed:semio-absent-package-fixture@absent`; both eager cases refuse with `importer chain`.
- Door entry capture under a simulated empty `node_modules`: before = m19's refusal, after = ok.
- `repo test-file …/🌱️self-heal/🟦️.ts`: first run (before the change, snapshot 4eda9f72ce2b) 12 pass, 4 fail (3 pre-existing: `typescript` resolvable through Bun's cache, eager-law corpus, 256-char path in the lane checkout `/Users/ueli/.lv/o/3f08/s/repo-2/…`); the reruns after the change could not start: the lane snapshot lacked a peer's brand-new `📥️inputs/🔏️revision/📦️metadata/🟨️.mjs` (`Cannot find module` in `📥️source/🔏️closure`), outside this change. Needs a rerun once that settles.
- Not run: m19 itself (next native attempt picks up the live tree).

## Files changed in this follow-up
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts`
- `…/🏛️sealed/🚦️trampoline/🟦️.ts`
- `…/🏛️sealed/✅️verification/🏃️promote/🟦️.ts`
- `…/🏛️sealed/🧪️tests/🚨️refusal-text/🟦️.ts` (new)
- `…/🏛️sealed/🧪️tests/🌱️self-heal/🔣️.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`

# Follow-up 2: finish the self-heal suite

## Snapshot bug (report to coordinator)
Local `repo test-file` runs (lane `repo-2`, `/Users/ueli/.lv/o/3f08/s/repo-2`) kept failing after several retries over about 30 minutes with `Cannot find module '../../📥️inputs/🔏️revision/📦️metadata/🟨️.mjs'`. On the live tree `…/🏗️build/📥️inputs/🔏️revision/📦️metadata/` (created 17:28 with `🟨️.mjs`, `🧪️tests`, `🧬️schema`) exists; in the lane the directory `/Users/ueli/.lv/o/3f08/s/repo-2/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️inputs/🔏️revision/` (mtime 13:12) still lacks the whole `📦️metadata` directory (snapshot reports "N copied" but not this new directory). The run that finally executed was handed to g1-m12 and used a fresh checkout, so it passed that step. The lane `repo-2` advance still drops this new directory.

## The four failures (all fixed); run on g1-m12 through `repo test-file`: 23 pass, 1 fail (the one failure is not among the four, see below)
- (a) Absent-package capture cases: they used `typescript`, which Bun resolves from its global install cache (`/Users/ueli/Documents/semio/.cache/b/d/m/j/<hash>/node_modules/typescript`) when the fixture has no `node_modules`, so the capture saw a candidate outside the root ("Closed authorizer relative source path required"). Fix: the capture cases now create an empty `node_modules` in the fixture (Bun never auto-installs then) and use the name `semio-absent-package-fixture`, which no resolver can find (`🌱️self-heal/🟦️.ts`, `🔣️.json`). Rest of the cases (including my `static-edge-from-lazy-module-makes-absent-package-eager`) stay.
- (b) Eager law / type-only case: `eagerClosureV1` counted lenient sites, among them `import {type B} from "types-two"` (erased by TypeScript but kept by Bun's type stripping, therefore lenient in the site scanner), as eager installed imports, which the corpus (`type-only-imports-are-erased`: eager `[]`) and the TypeScript-parser oracle reject. Fix in `🏛️sealed/🌱️eager-closure/🟦️.ts`: a lenient package site is never counted (relative lenient sites are still followed). The front-door eager law (`nx`, `yargs`, `typescript`, `@iarna/toml`, `x` in the lane snapshot) is empty on the live tree and on g1-m12; the old lane snapshot predated the peers' lazy-import fixes.
- (c) 256-character path: not a repository path. The test built its fixture under `os.tmpdir()` (on macOS `/var/folders/pm/<hash>/T/` plus `semio-self-heal-XXXXXX`, 71 characters; realpath `/private/var/…` adds 8 more) and the deepest captured file is 181 UTF-16 characters (`…/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🗂️members/🔎️scan/🔐️digest/🧬️schema/🔣️.json`); 71+181 stays under 256, 79+181 does not once the capture works on the physical path. The repository itself is within the limit. Fix: the fixture root is `/tmp` on POSIX (`tmpdir()` on Windows, whose temp path is short), giving 27 characters (209 total).
- (d) Front-door "without any installed package" test: it failed for the same two causes, (a) (Bun cache resolving `typescript`) in the capture and (c) (path budget). With the short root the capture returns exactly `installed:typescript@absent` and `installed:vitest@absent`, no non-absent target, and passes.

## Open item that is not mine
`loader case installed-while-running-is-used` fails (`Cannot find package 'semio-absent-package'` from the captured loader). That case, the whole `loader` corpus and the `closureAbsentVersionV1`/`row.dynamic` refinement of the admission are another lane's concurrent work in the same files (the test and `authorizers/🟦️.ts` changed under me during this task); I did not touch it.

## Files changed in this follow-up
- `…/🏛️sealed/🌱️eager-closure/🟦️.ts`
- `…/🏛️sealed/🧪️tests/🌱️self-heal/🟦️.ts`
- `…/🏛️sealed/🧪️tests/🌱️self-heal/🔣️.json`

# Follow-up 3: `loader case installed-while-running-is-used`

Corpus intent (`🌱️self-heal/🔣️.json` `loader`): a snapshot captured without a package (`installed:<pkg>@absent`) starts, uses the package when it is installed later in the same process, and a start that finds it already installed reports drift. The test fixture already had an empty `node_modules` and the unresolvable name, so the failure was a loader defect, not a fixture one: `Cannot find package 'semio-absent-package' from '/semio-source:/private/tmp/…/a.ts'`.

## Cause (two defects in `📥️source/🔏️closure/🍞️bun/🟦️.ts`, the immutable loader)
1. Bun caches a failed resolution. The start-up drift check resolved every `installed:` target with `createRequire(...).resolve`; for an `@absent` target that call fails, and every later resolver call for the same package in this process fails too, even after the package is created (reproduced in isolation: `Bun.resolveSync` and `createRequire().resolve` both stay failed, only a fresh `import()` is unaffected).
2. For an absent target `redirect` left the specifier untouched, so a later `import("pkg")` inside a captured module (namespace `semio-source`, bogus directory `/semio-source:/…`) went straight to Bun's resolver and never reached the loader's `onResolve`, which resolves relative to the real importer.

## Fix
- The start-up drift check for an absent target no longer calls the resolver: it probes `node_modules/<package>` in the importer's ancestor directories with `fs.existsSync` and reports `installed-drift` when it is there (`absentInstalled`). Non-absent targets are checked as before.
- `redirect` now rewrites an absent target to a `semio-installed:<token>` specifier whose entry is resolved lazily (`lateEntries`), at the time of the first import, through the same `installedEntry` path as an installed package (owner registration, pending-import accounting). A never executed lazy site stays free.

## Verification
- Single-case harness (`🗑️generated/worker-w/loader.ts`): `installed-while-running-is-used` prints `late` (status 0) after the fix; both `unused-lazy-*` cases still print `ran`.
- `repo test-file …/🏛️sealed/🧪️tests/🌱️self-heal/🟦️.ts`: **24 pass, 0 fail** (snapshot e4e12b93b587, 239.5 s). The lane snapshot problem did not occur in this run (snapshot advance copied 328 files), snap-x owns it.

## File changed
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🍞️bun/🟦️.ts`
