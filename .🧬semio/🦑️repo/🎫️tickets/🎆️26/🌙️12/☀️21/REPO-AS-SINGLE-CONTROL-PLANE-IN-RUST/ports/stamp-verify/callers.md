# 🔎️ Who calls the checkout snapshot capture (22.12.)

Source reading only, nothing run. `verify` = the capture's own check of an existing generation (`checkGeneration`), which the chain patch sends to the native worker. `seal` = stamping at capture time.

Paths: `F` = `🧰️framework`, `OS` = `F/🛍️products/💻️os/🔨️modules`, `LIB` = `F/🛍️products/🦑️repo/🔨️modules/📚️library`, `REL` = `F/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/🔨️build/📦️release`.

| Caller (file:line) | Reached by | Native verify | Seals |
|---|---|---|---|
| `REL/checkout.ts:62` (`captureFrozenRepoReleaseSourceV1`, `capture` defaults to `captureCheckoutSnapshotV1`, line 37), called from `REL/🟦️.ts:227` | **install**: `repo run repo-mcp:install` → `dependsOn: build` → release build. Not when a promoted green release is adopted instead (`REL/🟦️.ts:248-258`). | only without a prior installation: with one it passes `fileObserver` (line 63) and the check reads every byte through the prior binary, as before | yes |
| `OS/🏃️run/🏗️bootstrap/🟦️.ts:65` (`:59` takes an existing cut) | workflow run from a source cut, release mode | yes | yes |
| `OS/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts:177`, from `:207`, `:226`, `:449` | component builds in release mode or with `snapshotSources` (`buildComponentClosureV1`: plugin build, packaging, materialization, playground, activation plugin, describe) | yes | yes |
| `OS/🌉️mcp/📡️stdio/🏗️staging/🟦️.ts:70` | `buildMcpArtifactV1` (OS MCP build target, `📦️packages/🦀️rust/📜️script.ts:94`, and native preparation) | yes | yes |
| `LIB/🎛️commands/🛠️dev/🟦️.ts:351` | dev launch of the OS MCP in release mode without a given binary | yes | yes |
| `LIB/🎛️commands/🛠️dev/📸️cut/🟦️.ts:97` | dev playground source cut | yes | yes |
| `LIB/🎛️commands/🛠️dev/📸️matrix-source/🟦️.ts:110` | process-matrix dev birth | yes | yes |
| `🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts:502` | local hub host with `snapshotSources` (dev, backup and shutdown drills) | yes | yes |
| `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts:116` | hub dev with a source cut | yes | yes |
| `F/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/📜️script.ts:12` | the capture CLI (`--step --owner`) | yes (a warm step/owner hit returns on the receipt alone) | yes |
| `…/📸️checkout-snapshot/🟦️.ts` `withProjectedCheckoutSnapshotV1` | projection of a retained cut | its two own `verifyCheckoutSnapshotV1` calls stay TypeScript; the inner capture uses the worker | yes |

**Not** callers: `withExistingCheckoutSnapshotV1` users (no capture, no check), and the 16–22 s snapshot step of `run`, `test-file`, `typecheck`, `test` and `cargo` (`LIB/🏗️build/📸️snapshot`, its own manifest; reported by a4e16).

Native verify and seal need `SEMIO_TOOL_SOURCE_SNAPSHOT` (the repo binary sets it for the scripts it runs). Without it, on Windows, or with an older binary, the TypeScript check runs.

**Who gains:** every capture that lands on a generation it already has, in the rows with "yes": the check drops from 65–91 s to the worker's time. A capture of new content pays the seal instead (3.4–3.8 s measured). Install with a prior installation gains nothing from `verify` and pays the seal.
