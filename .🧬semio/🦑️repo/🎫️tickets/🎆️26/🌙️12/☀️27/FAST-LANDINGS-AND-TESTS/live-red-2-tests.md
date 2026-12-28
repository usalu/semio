# Tests to run for `live-red-2-stage` (20 files, on `check-group-1b-stage`), 27 Dec

Type check with `type-check-stage.ts check-group-1b-stage live-red-2-stage`: 0 new errors, 22 old.
`L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`, `P` = `🧰️framework/🔨️modules/🏃️process`. No listed test loads an entry program of replica, mesh, launcher, warden, resident or sidecars, and none runs `repo run` (the `repo` command lines in them are data for injected ports).

## Test files the stage changes

| file | scratch copy |
|---|---|
| `P/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts` | only `-t "durable staged receipt"`: passes, old text fails |
| `P/🎛️owned-execution/📥️capture/🧪️tests/⏱️deadline/🟦️.ts` | 2 pass, old text 1 fail |
| `P/🎛️owned-execution/🧪️tests/🟦️.ts` | 6 pass 1 fail (the drain test fails in the copy with both texts) |
| `L/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet-only/🧪️tests/🟦️.ts` | 3 pass; the Python comparison cannot run in the copy (no locked Python there; the script gives the same output on old and new vectors) |
| `L/🎛️commands/🗂️registry/🧪️tests/🟦️.ts` | `-t "provisioning never seals"` passes |
| `L/🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🧪️tests/🟦️.test.ts` | 10 pass |
| `L/🏗️build/⚙️operations/🧪️tests/📦️requirements.test.ts` | passes |
| `L/🏗️build/🦀️cargo-closure/🧪️tests/🧰️direct/🟦️.ts` | 5 pass |
| `L/🏗️build/🦀️test-rust/🧪️tests/retained-client.test.ts` | passes |
| `L/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🧪️tests/🟦️.ts` | fails in the copy with both texts (no pinned cargo there) |
| `L/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/📦️artifacts/sealed-receive.test.ts` | not run |
| `L/🏗️build/📏️incremental/🧪️tests/🟦️.ts` | not run |
| `L/🏗️build/📸️snapshot/🧪️tests/🟦️.ts` | not run; large, starts cargo; imports the replica's edit-health library (no entry program) |
| `L/🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/🦀️dependency-recovery/🟦️.ts` | not run |

## Nearest tests of the changed program files

| program file | tests (none run) |
|---|---|
| `L/🏃️process/🟦️.ts` | `L/🏃️process/🦀️cargo/📸️retained-check/🧪️tests/🟦️.test.ts`, `L/⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/retained-check.test.ts` |
| `L/🏗️build/📸️snapshot/🟦️.ts` | the snapshot test above, `…/📸️snapshot/🧪️tests/📦️packed-manifest/🟦️.ts`, `…/📸️snapshot/⏩️advance/🧪️tests/🟦️.ts` |
| `L/🏗️build/🔬️test-file/🏃️run/🐹️go/🟦️.ts` | `…/🐹️go/🧪️tests/public-handoff.test.ts` |
| `L/🏗️build/🚪️door/🧯️dependency-heal/🟨️.d.mts` (types only) | `…/🧯️dependency-heal/🧪️tests/🟦️.ts`, `…/locked-bootstrap.test.ts` |
