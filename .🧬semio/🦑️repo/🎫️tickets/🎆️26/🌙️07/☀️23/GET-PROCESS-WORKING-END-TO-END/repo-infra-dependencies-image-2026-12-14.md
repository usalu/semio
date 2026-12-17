# Dependencies image: root cause and fix (2026-12-14)

## Canonical root
The checkout (`.cache/b/<x>/fixed.dmg`, mounted at `.cache/b/<x>/m`) is canonical on this machine: the checkout is provisioned, exec on images mounted there works (probe: bun --version ok), no state-choice marker exists, and the receipts (`image.json`) in the checkout match the checkout images. `SEMIO_MACHINE_STATE_DIRECTORY` is not declared in agent shells.

## Root causes
1. `.cache/b/d/fixed.dmg` was a symlink to the state directory. The kernel image inventory names the resolved path, so `doctor::ports::attached` (exact string compare) never saw the image as attached: it was classified `detached` instead of `misplaced`, the repair did not detach it, and the attach failed ("did not attach").
2. The storage probe and grow code used `symlink_metadata` for the backing size (61 bytes for the symlink): "image smaller than need", and the Native publication check (`Exact canonical persistent Native publication required`) compared lstat of the symlink against the receipt identity (dev/ino/size of the real file). A symlinked `fixed.dmg` can never satisfy the publication.
3. `node_modules` links (326) pointed into the state-directory mount of the image; after the move they dangled. The generation stores of the six scopes were emptied by interrupted/concurrent `repo dependencies ensure` runs (others use `timeout 60/90`), so the tool could not load its own parsers (`@iarna/toml`, `typescript`).

## Fix
- Code: `ports::attached` also matches the canonicalized image path; probe and grow measure the backing through symlinks (`fs::metadata`).
- State: detached the image, replaced the symlink with the real file by rename (same inode as the receipt), removed the stale state receipt; `repo doctor --fix --only=storage` attached it at `.cache/b/d/m` (doctor: healthy). Repointed the 326 `node_modules` links (`repoint-dependency-links.sh`), bootstrapped the tool with temporary links to `@iarna/toml` and `typescript` from an older complete generation so `repo dependencies ensure` could rebuild the stores.

## Reclaimed (disk free 12 GB -> 47 GB)
Ejected (no `lsof` holders) and removed the duplicate state-directory images l, t, g, o, r (r was 28 GB on disk). Moved the only copies p (8.9 GB) and n into the checkout by rename. Untouched: `state/.../b/r.g1` (2.4 GB real, the generations ledger names gen 1 as open) and `.cache/b/r.unpublished-20261213T0946` (515 MB): they need the storage layer's generation retirement, not hand deletion.

## Follow-up (same day)
- `repo dependencies ensure` completed (exit 0, ~37 min offline rebuild) and is idempotent (second run 4 s, exit 0). The temporary bootstrap links were replaced by ensure; root `node_modules` is a link into generation 82816453106c24a5663a.
- Why the generation stores were empty: moving the image mount from the state directory to the checkout made every generation count as relocated (absolute bindings differ); `discardRelocatedJavascriptDependencyGenerationV1` / `discardUnreadyJavascriptDependencyGenerationV1` (dependencies/storage/TS, line ~1070) then delete the generation directory in place before the replacement is ready, and the tool loads its own parsers (`@iarna/toml`, `typescript`) from that generation. A cancelled or concurrent ensure after that point leaves no usable generation. Atomic fix (build the replacement in a staging capsule, flip the pointer, only then retire) is NOT done; the other agents' `timeout 60/90` wrappers only cut that rebuild short and made it worse.
- New repair `storage-orphans` / rule `storage.image-orphaned` (doctor Rust: probes/storage/orphans, rules, policy, schema OrphanFacts, TS type, fixture case + oracle entry). Duplicates under the unused root need a fixed.dmg and a canonical owner, retired generations come from the partition ledger, `.unpublished-*` are orphans; lsof (failing lsof = held) and non-forced detach guard every removal. Tests: 4 orphan tests plus the doctor oracle suite pass (`cargo test -p semio-framework-repo-doctor`, `-p semio-framework-repo-cli --lib doctor::probes`).
- The rebuilt `repo` binary is NOT installed: `repo run repo-mcp:install` fails in `bun test` with `Installed package changed since capture: playwright (absent -> installed)`; the installed doctor therefore does not yet know `storage.image-orphaned`.
- Images n and p moved into the checkout kept the state-directory ancestry in `image.json`; re-receipted with `rebind-moved-image.py` (verifies inode, size and a single link of the backing file, detached empty mount point; replaces only ancestry and mount directory identity) and re-attached through the doctor; content of p intact (`browser/prototype/modules` present). The doctor repair for this case is not implemented yet.

## Open
The doctor has no repair that reclaims images of the non-canonical root or retired generations; that repair is not implemented. Rust changes are unbuilt/unverified (cargo capacity); the sealed `repo` binary still has the old doctor.

## Files changed
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔌️ports/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/📈️grow/🦀️.rs
- this ticket: repoint-dependency-links.sh

## Follow-up 2 (2026-12-14, later)

### Dev server blocker (`Original published backing device namespace required`)
Check: `bind_published` / `bindPublishedNativeImageMountDirectoryV1` (`💾️storage/🌐️platform/📋️contract/📂️mount`) requires `receipt.mountDirectory.dev === receipt.dev`: the mount directory of a receipt lives in the namespace of the published backing device (the device numbers differ after a reboot; the runtime maps the published namespace to the current `request.backing.dev`). `rebind-moved-image.py` wrote the current device (16777231) into `mountDirectory.dev` while `dev` kept the published 16777229. Repair: `mountDirectory.dev` of `.cache/b/p/image.json` and `.cache/b/n/image.json` set to `String(receipt.dev)` by atomic rename of the receipt only (inode, size, ancestry, mount directory inode untouched; images stayed attached, p content `browser/prototype/modules` intact). The dev server then passed the storage check (the `dev` run continued into `playground:run-source`). `m-stranded-1797211245206` in p holds content the doctor moved out of the bare mount point before attaching; untouched.

### 1. Installed repo and the capture check
Root cause of `Installed package changed since capture: playwright (playwright@absent -> installed)`: the sealed snapshot (promoted 01:31 while the image was broken) recorded `playwright` as an absent installed package, and the sealed drift check never looked at it: `sealedTreeOfCaptureV1` kept only `absent`/`directory` observations and ignored `package` observations, so the snapshot stayed "fresh" (`checked.json drifted:false`) after the dependency generation was rebuilt, and the runtime guard in the loader refused it. Fix (`🏗️build/🏛️sealed/🟦️.ts`): an unresolved package observation contributes `node_modules/<package>` of the importing directory and every ancestor as remembered absences (`sealedUnresolvedPackagePathsV1`), so installing the package drifts the snapshot and the promotion recaptures. Test: `🌳️drift/🧪️tests/🕳️unresolved-package`. `SEMIO_REPO_SEAL=promote repo doctor` recaptured; `repo run repo-mcp:install` then built and installed generation 8bb003158e4a... (exit 0, `/Users/ueli/.local/bin/repo` dispatches to it). Doctor now reports `storage.image-orphaned`.

A second install for the rebind repair (below) is run after item 3; see "Install 2" at the end.

### 2. `repo doctor --fix --only=storage`
`repaired storage-orphans: 2 item(s), 21032697856 bytes freed` (`state/3f08bbea/b/r.g1` and `.cache/b/r.unpublished-20261213T0946`, both judged dead by ledger and lsof); host free went 20.8 GiB to 40.4 GiB; verdict `healthy: nothing blocks or slows work`, no findings.

### 3. Rebind as doctor repair
`doctor/🔎️probes/💾️storage/🧷️rebind` (`ancestry`, `plan`, `rebind`) replaces `rebind-moved-image.py`; `repair_images` (`storage-images`, run by `repo doctor --fix --only=storage`) calls it between the stranded-content move and the attach. It re-receipts only when the backing file is a regular file with the receipt's inode and size and one name; it replaces the ancestry chain and, when the mount point is a detached empty directory, the mount directory identity in the published device namespace (the dev field the script got wrong). Anything else leaves the receipt alone. Tests: 3 in `rebind_tests` (moved image rebound and idempotent, hard link or size change refused with the receipt untouched, entries in the mount point keep the held mount identity); `cargo test -p semio-framework-repo-cli --lib doctor::probes::rebind` passes. Policy text (`🔣️policy.json`, `storage-images` summary and safety, en and de) updated. The ticket script stays as the input it was and must not be used (wrong `mountDirectory.dev`).

### 4. Atomic `repo dependencies ensure`
The generation name did not contain the store root, so a moved store reused the names of the published generations while their receipts named the former root; ensure then deleted the published directory in place (`discardRelocatedJavascriptDependencyGenerationV1`) before rebuilding it. Now `javascriptDependencyContentKeyV1` includes the canonical store root (`storageRoot`, like the link root): a moved or relocated store gets new generation names, the replacement is built beside the published generation, the pointer flips only after the build (existing publish phase) and the unreferenced old generation is retired by the generation collection. The relocated-discard path (`javascriptDependencyGenerationRelocatedV1`, `discardRelocatedJavascriptDependencyGenerationV1`) is removed; only the discard of a never-published (unready) generation remains. Test: content-key suite (`🧪️tests/🗝️content-key`, TypeScript against the python oracle, new case "another store root moves the key", canonical store root required). Names are recomputed only when the inputs or the root change: the next `repo dependencies ensure` after the promotion stayed a no-op (exit 0, 4 s, node_modules still generation 82816453106c24a5663a).

### Capture of an installed package below the checkout
With the canonical image mounted inside the checkout, a source closure (`installed:false`) that reached `@tailwindcss/vite` through `build-tooling` resolved it to `.cache/b/d/m/j/<generation>/node_modules/...`, a path below the checkout, and refused it (`Concrete captured workspace path required`), which broke every graph-reading `repo run` and `repo typecheck`. Fix (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts`): in a source closure a package that resolves into a `node_modules` directory is third party, observed but not captured. Test: `🧪️tests/📦️installed-in-checkout`.

### 5. End to end
- `repo dependencies ensure`: idempotent (exit 0 twice, seconds).
- `repo capacity run --memory=512 --cpu=1 -- true`: granted (waited 33 s behind other agents' typecheck and cargo grants, 8.9 GB available, 3.3 GB floor).
- `repo run repo-mcp:test-install`: exit 0 (before the capture fix it failed in graph inference).
- Full `repo doctor` (not `--only=storage`): the storage section is clean; the verdict stayed `blocked` only because of the error finding "exec of process ... waits 1403 s for machine capacity" (other agents' memory grants); see the final check below.

### Open
- `repo typecheck` exited 2 on the `framework-actor-rs:typegen` run with the same capture error before the capture fix; rerun it after the fix.
- `r.g1` and the unpublished directory are gone; the 6 superseded dependency generations (449 MB) are for `repo cache gc` after the retention hour.

### Files changed (this follow-up)
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🌳️drift/🧪️tests/🕳️unresolved-package/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/🧷️rebind/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/💾️storage/🧷️rebind/🧪️tests/🦀️.rs
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔣️policy.json
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧪️tests/🗝️content-key/{🟦️.ts,🔣️.json,🐍️.py}
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts
- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/📦️installed-in-checkout/🟦️.ts
- state: `.cache/b/p/image.json`, `.cache/b/n/image.json` (mountDirectory.dev)

### Install 2 and final checks (2026-12-14)
`repo run repo-mcp:install` (second run, with the rebind repair) installed generation 77fcaaf1eb4199ae7177e849e5915de449027149553ce889698a3691a297bf8a (exit 0); the first took about 30 min of release build behind a fleet build claim that lapsed after about 12 min. After it: `repo dependencies ensure` exit 0 (no-op), `SEMIO_REPO_SEAL=promote repo doctor` exit 0, full `repo doctor`: `degraded: work runs, but something slows it`, 0 errors, 7 warnings (tools bazel/docker/ffmpeg/gh not installed, no graph generation, capacity waits behind other agents' grants), no longer blocked.
