# Dependencies image deleted twice on 2026-12-14

## Cause

The fleet mesh sidecar deletes whole build images (`fixed.dmg`, `image.json`, mount dir) when the host volume is below its reclaim trigger. `meshRetireImagesV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs` keeps an image only if
- it was written within `imageQuietMilliseconds` (15 min),
- a process has an open file on its mount (`lsof`), or
- `hdiutil detach` refuses.

`node_modules` symlinks hold no open file, so an in-use dependencies image passes all three checks. It is detached with a plain `hdiutil detach` and then removed with `rmSync(fixed.dmg)`, `rmSync(image.json)`, `rmdirSync(m)`. This leaves exactly the observed empty `.cache/b/d`. The product guard `requireNativeImageUnlinkedV1` is never consulted, because the sidecar is a standalone `.mjs` with no dependency on it.

## Evidence for the 14:03 trigger

`~/Library/Application Support/semio/fleet/mesh/collect.jsonl` (the mesh collect log), timestamps in local time (epoch ms 1797253393207 and 1797253395009):

- 14:03:13 `o` "Retiring build image o ... free space 21.66 GiB below the reclaim trigger 28 GiB (the hard floor plus its margin)" then "removed".
- 14:03:15 `d` "Retiring build image d (3.18 GiB, last written 0 h ago); free space 21.61 GiB below the reclaim trigger 28 GiB" then "Retired build image d: 3.18 GiB freed".
- `p`, `t`, `l`, `r` were kept as "written N min ago" (quiet window).

Unified log (`/usr/bin/log show`) shows `diskarbitrationd` unmount and eject of two disks at 14:03:13 and 14:03:15 (`diskimagesiod` for disk6 and disk10 shut down). Directory mtimes: `.cache/b/o` 14:03:13, `.cache/b/d` 14:03:15.

The trigger is therefore not disk pressure in the sense of 5.6 GB free. The mesh floor is 24 GiB (`floorBytes` 25769803776) plus a 4 GiB trigger margin = 28 GiB, and the host sat at about 21.6 GiB free. The run at 14:03:15 came from the sidecar's disk collect loop. The `cargo` wait ("Waiting for host recovery") and `repo test-file` were bystanders. The test-file snapshot capture (106 s) just happened to span the deletion, and its later `Cannot find module 'vitest/config'` was a consequence.

The first deletion at ~12:18 has the same signature: collect.jsonl line for `d` (atMs 1797247138287, free 3.52 GiB, floor 28 GiB) and then `o`. Earlier days show the same for `p`, `s`, `o`, `d` (collect.jsonl lines 91-134).

## Why `repo doctor --only=storage` was healthy

The probe reports `state: absent, image: none` for an existing empty partition directory, and no rule fires. The only "image is referenced" signal is `loaderBlocked`, which looks at the root `<checkout>/node_modules` link. In this checkout the root `node_modules` is a real directory; the 327 links are per package and point into `.cache/b/d/m/j/<gen>/w/<n>/node_modules`. The orphaned fixtures `🧪️tests/🧫️fixtures/loader-backing.json` and `loader-missing.json` expect a `storage.loader-backing-missing` rule that does not exist yet; they are not wired into any test.

## Fix

1. Mesh sidecar (root cause), files in `🕸️mesh`:
   - `🟨️.mjs`: new exported `meshImageConsumersV1(base, deadline, policy)`. It lists generations (`m/j/<20 hex>`), pointers and consumers inside an attached image, and otherwise does one bounded walk of the worktree (skipping `.cache`, `.git`, `target`, every `node_modules`) for a `node_modules` symlink whose target lies below the image, alive or dangling. A worktree that cannot be scanned within `imageLinkScanEntries` (1 000 000) or before the deadline counts as using the image (`unscanned`). `meshRetireImagesV1` now asks this before it detaches anything and keeps the image as state `linked` (new notice `mesh.image-linked`, English and German). A `ports.consumers` seam exists for tests.
   - `🧬️schema/🔣️.json`: `imageLinkScanEntries` policy value, `linked` in the image state enum, notice `mesh.image-linked`.
   - `🟨️.d.mts`: types for the new function and port.
2. Doctor (`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor`):
   - `🔎️probes/🦀️.rs`: `links_into` (bounded, cancellable walk) sets `linkedBy` on partitions that are `absent` with a missing backing file but an existing directory. It runs only on macOS and only when such a partition exists, so a healthy machine pays nothing.
   - `🧮️analysis/🦀️.rs`: new finding `storage.referenced-image-missing` (error) when a link points into a partition that is not mounted and has no backing file.
   - `📖️rules/🔣️.json`: the rule, bilingual, fix `repo dependencies ensure`.
   - `🧬️schema/🔣️.json` and `🟦️.ts`: optional `linkedBy` fact.
   - `🔎️probes/💾️storage/🧪️tests/🦀️.rs`: test for a dangling link into a retired dependencies image (finding with link path) and for an unrelated link (no finding).

## Not changed, follow-up

- The product-side guard `nativeImageConsumersV1` (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/📋️contract/🟦️.ts` and `🦀️.rs`) still sees only the root `node_modules` link and, while mounted, generations/pointers/consumers. A mounted in-use image is protected by its generations. An unmounted image with only package-level links is not seen. Closing this needs the same bounded link walk in both implementations and an extension of the shared corpus `🧪️tests/🧷️consumers.json`.
- The running sidecar executes adopted code from `~/Library/Application Support/semio/fleet/entry/code`. The fix reaches it only after the next adoption/restart of the fleet mesh service. Until then the old code can still delete the dependencies image whenever free space is below 28 GiB.

## Tests

- `repo tools exec bun -- test ./🧰️framework/.../🕸️mesh/🧪️tests/🟦️.ts`: 32 pass, 0 fail (includes the new test "collect keeps an image that a node_modules link, a generation, a pointer or a consumer still uses ... as an independent find oracle agrees": link into a live store, dangling link, generation, pointer, consumer all kept as `linked`; the unused image is removed; the shell `find` oracle agrees with the link detection; a tiny scan bound yields `unscanned`).
- `repo test-file` could not run: JS deps were still being restored (`vite` missing).
- Rust doctor test `storage_tests::a_node_modules_link_into_an_image_that_is_gone...`: not yet run; `repo cargo ... test --lib -- storage_tests` stops in generated-source producers with `Cannot find package 'ajv'` until `repo dependencies ensure` finishes.
