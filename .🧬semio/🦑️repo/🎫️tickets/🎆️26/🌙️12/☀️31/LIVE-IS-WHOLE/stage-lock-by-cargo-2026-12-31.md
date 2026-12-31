# `repo stage lock` completes locks with Cargo (2026-12-31)

Stage, not landed: `~/.local/share/semio/stage-lock-completes-by-cargo-stage/` (`after: lock-watch-code`). The live tree was not written apart from this file.

## What changed

The plain form (no `batch`, no `--stale`) lays no overlay and reads no manifest inventory.

1. It takes the package names of the changed, added and deleted manifests (old and new text).
2. It lists the tracked `Cargo.lock` files with git and keeps those that list one of these names without `source`.
3. It adds the workspace each changed manifest belongs to.
4. Offline, `lockCorrectionV1` completes the locks. With `--online`, the Cargo ingress runs in a folder of links.
5. `lockCheckV1` checks the members of each affected workspace.
6. The locks go into the stage with `landStageWriteV1` and `landDeleteV1`.

| File (under `…/🏗️build/`) | Change |
|---|---|
| `🚉️land/🎭️stage-run/🔒️lock/🎯️affected/🟦️.ts` | new: affected workspaces |
| `🚉️land/🎭️stage-run/🔒️lock/✅️completion/🟦️.ts` | new: the plain flow |
| `🚉️land/🎭️stage-run/🔒️lock/🟦️.ts` | the plain form goes to the new flow |
| `🚉️land/🎭️stage-run/🔒️lock/🧪️tests/🟦️.ts`, `🔣️.json` | new cases; old plain-form cases moved to the new seams |
| `🚉️land/🎭️stage-run/📖️texts/🔣️.json` | new texts, English and German |
| `🚉️land/🎭️stage-run/🧬️schema/🔣️.json` | five values in definition `Lock` |
| `🚉️land/🎭️stage-run/🐑️clone/🟦️.ts` | the git lister is exported |
| `🚧️limits/🔒️lock/🟦️.ts` | optional port `members`, so a check in slices computes the member list once |

## Measured

One path dependency (`semio-framework-native-storage-extent`) added to `semio-framework-capacity-decision` in the root workspace (1,040 members, lock 895 KB, 2,197 packages). Load average was 55 to 65 on 10 cores.

| Phase | Seconds |
|---|---|
| listing and reading 194 tracked locks (84 MB) | 1.1 |
| laying the view | 0.1 |
| Cargo completes the lock | 44.3 |
| Cargo judges the lock | 42.3 |
| lock check | 4.9 |
| total in process | 92.8 (wall 102) |

Earlier runs took 82 and 101 s. Maximum resident set was 421 MB (`/usr/bin/time -l`).

Files read: 194 lock files, the changed manifest and those above it, and 1,498 distinct files in the lock check (counted in a separate script over the same members). Cargo reads the member manifests itself, twice.

The staged lock is byte for byte what `cargo update --workspace --offline` (38 s) makes in a separate folder of links. It differs from live by one line.

Cancel on the same case, time from the abort call to the answer:

| Phase | ms |
|---|---|
| git listing | 2 |
| reading locks | 4 |
| laying | 5 |
| Cargo completes | 60 |
| Cargo judges | 243 |
| lock check (stand-in lock) | 9 |

The lock check works in synchronous slices, so the abort itself can be heard late. In one run it was about 0.7 s late.

## Tests

Run with `~/.bun/bin/bun --config=/dev/null test --preload <scratch>/preload.ts <live test path>`. The preload serves the text of this stage and of the correction module (first `lock-watch-role`, after the split `lock-watch-code`) at the live paths. The repo's own test preloads were therefore not active. A folder of links did not work: live modules refuse linked folders when they load.

- `🔒️lock/🧪️tests/🟦️.ts`: 41 pass, 0 fail. Real Cargo is the oracle.
- `🐑️clone/🧪️tests`: 5 pass. `🧽️residue/…/🪞️sealed-read`: 2 pass. `🚧️limits/🧪️tests/🧭️module-paths`: 5 pass.
- `🚧️limits/🧪️tests/🔒️lock`: 2 pass, 1 fail. It fails on live without the stage too, with the same output under the preload.
- `🔒️lock/🧪️tests/closed-slices.test.ts`: does not load, on live without the stage too.
- `tsc` over the staged files with the root `tsconfig.json` and `preserveSymlinks`: no error in the staged files, `stage-run`, `limits` or `lock-correction`. It reported errors elsewhere, caused by the linked tree.

The tests were written after the code, not before it.

## Not run

- `--online` with the real `repo cargo` ingress. Only the test seam and a fake were used.
- The stage-run main tests and the fleet tests (both use the changed texts file).
- `repo stage quickcheck`, `repo land check`, Windows, Linux.

## Differences from before

- `--online` runs in a folder of links instead of the overlay. It needs the sealed live door and refuses without it. A cold `repo` booted inside links could write into live folders. Cancel answers at once, but the end of the ingress's grandchildren is not verified.
- A lock that would change outside packages is named and left out. The other locks are staged and the exit status is 1. Every other failure stages nothing.
- A new workspace with registry dependencies has no old lock, so all of them count as outside. It needs `--online`.
- Only tracked locks are seen. A lock that is new in the replica and not yet in the git index is found only if a changed manifest belongs to its workspace.
- A live lock that changes during the run fails the run.
- `overlay` in the JSON answer is empty.
- A staged lock is the starting text, as before.

Still the old way (overlay and inventory): `--stale`, `--batch`, `cargoLockOwnerManifestsV1`.

## For the author of `lock-correction` (file not changed)

- Completing and judging take about 40 s each on the root workspace and say nothing in between. A heartbeat would help. It is worth checking whether judging can be made cheaper.
- `lockUnionV1` reads the index listing in one `readdir`, which an abort cannot interrupt.
- It reads with `readFileSync`, not `landLiveTextV1`. The stage passes the starting lock in the overlay, so only manifests are affected. This is inferred, not tested under a sealed image.
- A package with its own lock that a workspace above excludes is answered `not-root`. None of the 194 tracked locks is in that case today.

## After the coordinator's decisions

Decided: the lock check stays; untracked locks are not searched; `--online` goes through the sealed live door only.

- `after` is now `lock-watch-code`.
- While Cargo completes, judges or locks online, the running step is repeated every 5 s with its elapsed seconds (`heartbeatMilliseconds`).
- If a changed manifest's own workspace has a lock that git does not track, the answer ends with a line that says so and that untracked locks of other workspaces are not searched.
- Lock tests against the `lock-watch-code` module: 43 pass, 0 fail. They also give 43 pass with `TMPDIR` below a `.cargo/config.toml` that names compiler wrappers that do not exist. A plain Cargo call fails there.
- `tsc` over the staged files again: no error in them.
- The measured figures above were taken with the module before it was mended.

The correction module became final at 16:28. `lock-tools-joint-CHECK-ONLY-stage` (26 files of both stages, never to be landed) was made at 16:39. The direct run of the lock tests over it gave 43 pass, 0 fail, and no code had to change.

Queued with `light-keeper.py add` as `lock-tools-joint-CHECK-ONLY-stage-f8d82d20-1798731606083` (`🔒️lock/🧪️tests/🟦️.ts`). The result was not in when this was written.

## Tonight's case: `pack-json-whole-set-stage` (prepared during the quiet, nothing run)

From the checkout root:

```
nice -n 19 ~/.bun/bin/bun --config=/dev/null ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️31/LIVE-IS-WHOLE/stage-lock-from-stage.ts" ~/.local/share/semio/pack-json-whole-set-stage --also=semio-plugin-instance-docs
```

- Progress goes to stderr. The answer goes to stdout: one line per lock (`regenerated and staged`, `already current`, or why it was left out), then the verdict. Exit 0 all good, 1 something left out, 2 refused, 130 cancelled.
- It writes `tree/`, `base/` and `stage.json` of the stage it is given.
- A reached lock is completed whole, so what was out of date before is mended too. A lock is reached if it lists a package of a changed manifest, or one named with `--also`. `--also=semio-plugin-instance-docs` reaches the locks that are out of date for that package.
- Not reached: locks that git does not track, and locks out of date for another reason that list none of these packages.
- Outside packages never change: such a lock is named and left out. Cargo runs with `--offline`. Index: `~/.cargo` and `.cache/f/lock-watch/fetched` only.
- Every staged lock was judged by `cargo metadata --locked` and by the lock check. One exception in the correction module: an answer that fails only at downloading a package counts as fitting, because Cargo compares the lock before that.
- Expected to be left out, from tonight's runs: `🌎️hub` (the member `…/🌍️en1997/✏️editor` does not load) and `📸️remodeling` (`las` 0.11.3 is in neither index).
- Results are written at the end only. A cancel stages nothing.
- Duration, inferred: 9 to 70 s per lock under load 55, so about 1 to 3 hours for some 200 locks.

Changes in the stage for this: ports `names` (the runner's `--also`) and `partial` (a failing lock is left out, the others are staged), and one test for both. The default behaviour is unchanged.

Not run: the runner, the two additions and the new test. After the quiet: the lock tests, then the runner on a one-lock case, before the real run.
