# 🔁 MCP gateway hot-swap investigation (read-only)

## Conclusion

The `repo dev mcp stdio os` launcher does not hot-swap on its own. It never watches the published executable, the catalog, or a digest on a timer, and it never polls on request. A refreshed publication is picked up only when a new launch of the launcher runs (session start, `/mcp` reconnect, or a restart of the MCP server). Pid 51373 will keep serving the Dec 14 build until then.

This is consistent with the code's own description. The belief that a publish swaps the child is not supported by the code. It is a wrong expectation, not a runtime bug in the swap path. There is one loose end that the code predicts but the live lease table does not show (see "Unverified" below).

## Facts checked on disk and in processes

| Item | Value |
|---|---|
| Launcher pid 51202 | bun, started Dec 14 00:50:50, argv `dev mcp stdio os --catalog ...` |
| Child pid 51373 | runs `/var/folders/xq/z6t8hmcd0qj871bx0sj7pbn80000gn/T/semio-mcp-h40W8k/s-uq6H2a/semio-os-mcp`, size 595197952 bytes (a private snapshot copy, not the publication) |
| Published MCP binary (what the launcher reads) | `.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype/semio-os-mcp`, size 595154064, mtime Dec 15 10:35:07 CET |
| Owner key | `sha256(resolved Cargo.toml path)[0:20]` = `6d3390d7b4aeb20c3436`, matches the publication dir (verified with shasum) |
| Publication marker | `.semio-artifact.json` = `{"version":1,"owner":"…/📦️packages/🦀️rust/Cargo.toml","files":["semio-os-mcp","semio-os-mcp.sources.json"]}` |
| Run dir `.cache/f/runs/20261215T084841256Z-39121-5y1rvn` | only `run.json` and `output.log`. It is a run log, not the publication. The binary was written to the publication dir at 10:35 CET. |
| Run result | exit 0, finished 10:37:37 CET. Its result notes that 1 file changed on the live tree while it ran, so the result describes the snapshot. |
| Child vs new build | sizes differ (595197952 vs 595154064), so pid 51373 runs an older build than the new publication. |

The new build's location is the same location the launcher reads. The `repo run @semio-tech/framework-os-mcp-rs:build --configuration=prototype` target is `MCP_BINARY_TARGET` (`📦️binary/🟦️.ts:44`) with `MCP_STDIO_BUILD_MODE_V1 = "prototype"`. So the build publishes exactly where the launcher's `withAdmittedPublishedCargoExecutableV1` looks.

## How the launcher works (code path)

Paths are relative to `/Users/ueli/Documents/semio`. Emoji directory names are abbreviated below as their folder names.

1. Entry. `🧰️framework/🛍️products/🦑️repo/.../🛠️dev/🟦️.ts`
   - `runMcpOs` at line 192. It calls `servePublishedMcpStdioV1(...)` at line 243 with `stage` and `createMcpPublicationProbeV1(launchEnvironment)`.
2. Root serve function. `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🟦️.ts`
   - `servePublishedMcpStdioV1` at line 118.
   - `serveUsable` (around lines 143-165) takes a reader lease on the published binary through `admit`, makes a private snapshot with `probe.snapshot(next.path)`, sets `selected` to that snapshot, starts serving, and then `finally{retireBinary()}` at line 163. The publication reader lease is released right after the snapshot, so the publisher is not blocked.
   - The staging loop calls `stage(MCP_BINARY_TARGET)` once per launch.
   - After staging succeeds, the final admit at lines 175-176 sets `selected = held.path`, which is the real published path. This lease is held until `closed`, which means until the launcher exits.
   - `refreshed` at line 181 compares the fingerprint of the new path with the one recorded at the first usable snapshot. This is computed once per launch.
3. Gateway. `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🟦️.ts`
   - `serveWarmMcpGateway` at about line 618. `launch.stage(...)` is called once, at line 732. Its result goes to `gateway.stagingFinished(status, changed)` at line 733.
   - `stagingFinished` (line 230): if the server is already running and `changed` is true, it calls `swap()`. This runs once per launch.
   - `swap()` (line 422): it returns early if a candidate exists (`swapAgain`), or if `state !== "ready"` (`swapWanted`). Otherwise it starts a candidate child through `startWarm()`, which spawns `launch.command()`.
   - `command: () => selected` (line 211 of the root module). After the final admit, `selected` is the published path, not the snapshot.
   - `release(child)` (line 515): the retiring child is stopped only when `child.pending.size === 0` (line 516). In-flight requests therefore keep the old child alive.
   - `crashed` (line 298) and `recover` (around line 316-318) call `swap()` when a child dies. They use the same `command()`.

## What triggers a swap

- Launch (staging completes): `stagingFinished` at line 230, once per launch.
- Models ready: `models` in the root module (`buildModel` path, around line 187-209) returns `changed`, and that triggers a swap (`prepareModel` path in the gateway).
- Child crash or exit with a non-zero code or signal: `serverExited` at line 272, then `crashed` at line 298 and `recover` at line 316-318. The restart uses `command()`.
- Candidate handshake ready: `promote` at line 499.

## What does not trigger a swap

- No `fs.watch`, `watchFile`, `chokidar`, or `setInterval` in the launcher or gateway. The grep over `🌉️mcp` and `🛠️dev` finds timers only in test workers.
- No digest poll. The probe fingerprint (`createMcpPublicationProbeV1`, root module line 99) is evaluated once at launch.
- No request-driven check. Requests go to the current child, and nothing compares the publication on the request path.

## Conditions that block a swap, once one is triggered

- A candidate already running: `swap()` only sets `swapAgain`.
- Gateway not in `ready` state: `swapWanted` is deferred.
- Old child with pending requests: it is kept in `retiring` until `pending` is empty (line 516). Its component leases are kept too.
- Refresh failure: the candidate is stopped and the old server stays (`refreshFailed`, line 529 region).

## Leases (`repo leases status`)

- Pid 51202 holds shared leases on `native-fixed-image:.cache/b/p` and on four `browser/prototype/component-models/...` artifacts (about 124161 s). This is the component-model reader that the launcher holds for its whole lifetime (`finalComponents` is retired only at `closed`, root module lines 180-181). It does not block a binary publish.
- Pid 51202 holds no lease on `.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype`. The binary reader was released right after the snapshot (line 163). This is why the publish at 10:35 was not blocked.
- The shared lease on the old binary that the question mentioned is therefore not on the MCP binary. The "old component models" lease is the component reader, which is expected for a long-lived launcher.

## Unverified

- The code predicts that a successful launch reaches the final admit (line 175), which would place a shared lease on `6d3390d7b4aeb20c3436/prototype` until exit. The lease table shows none for pid 51202. Two explanations fit: the staging status at launch was non-zero (so `selected` stayed at the snapshot), or the final admit did not complete. No launcher stderr log was found on disk to decide which. If the final admit did complete, a later crash-restart would spawn from the published path (the new build) rather than the snapshot. That would be an unplanned upgrade on crash.
- Only the mtime of the publication was checked. Its digest was not compared against the snapshot, to keep the run read-only and fast.

## Recommended actions (not performed)

- Restart the semio MCP server (reconnect or start a new session) to pick up the new publication. A fresh launch admits the newest publication at once through `serveUsable`.
- If an on-publish hot-swap is wanted, that is a feature gap to design, not a fix. It would need a publication-change trigger, for example a watch on `.semio-artifact.json` in the publication dir, or a digest check on each request. Each option would need to respect the `swapAgain` and `retiring` rules above.
- Optionally make the launch log record the stage status and whether the final admit happened, so the unverified point can be settled from the log.

## Implementation: publication observation and crash restage

Both defects are fixed in the launcher; the gateway swap path is reused unchanged. A running launcher process still serves its already-loaded code, so the fix takes effect at the next launch of `repo dev mcp stdio os` (reconnect or restart of the MCP server).

### Design

- **Schema first.** `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧬️schema/🔣️.json` gains the definition `Publication` (marker name, `debounceMilliseconds` 250, `fallbackMilliseconds` 5000, the four log lines). It also states the completeness and swap laws.
- **Probe (`mcp/🟦️.ts`, `createMcpPublicationProbeV1`).**
  - `complete(binary)`: the marker beside the executable names version 1, lists the executable and every listed file exists as a file.
  - `watch(binary, changed, signal)`: `fs.watch` on the publication directory and its parent (the publisher replaces the directory), debounced; a poll every `fallbackMilliseconds` as the cross-platform fallback (also covers missing directories and lost events). All timers are unref'd and stop on abort.
- **Launcher (`servePublishedMcpStdioV1`).**
  - The former `serveUsable` is now the shared `refresh(strict, notify)`: admit the publication (shared lease, released right after the private copy), fingerprint, snapshot, select, update the component environment, signal the gateway through `serving()` (= `markUsable()` = the existing `swap()` path with the drain rule at gateway `release`, line ~516).
  - After `prepare` ends (any status, as long as a publication was admitted) the probe watch starts. `observe()` is single-flight with an `again` flag: equal fingerprint returns, an incomplete publication logs once per fingerprint and swaps nothing, a complete newer one goes through `refresh(true)` and logs `swappedLine`. The gateway announces `list_changed` on promote as for every swap.
  - `command` is now `restage`: before every spawn (crash restart included) a newer complete publication is re-copied and selected, so a crash never reuses the stale launch snapshot (`restagedLine`). An incomplete newest publication keeps the current snapshot.
  - With a probe the final admission no longer holds the published executable for the whole lifetime (that would block the next `repo run ...:build` writer and defeat observation): it runs through `refresh(true, false)` and its result feeds the existing `changed()` verdict. The no-probe path (tests, `SEMIO_OS_MCP_BIN`) is unchanged and nothing is observed under `SEMIO_OS_MCP_BIN`.
- **Not done.** Component-model-only changes made outside the launcher are not observed (the fingerprint covers executable stamp plus catalog files); launcher-built models already swap through `models`. After a crash restage the component environment is not re-admitted until the next observed change.

### Files changed

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🚪️gateway/🧬️schema/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔭️publication-revalidate/🔣️.json` (final reader now leaves before `status`, rule text) and `.../🟦️.ts` (the harness reads the served copy when `serving` fires, because a superseded snapshot is now retired)
- new `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧪️tests/🔭️publication-observe/🔣️.json` and `🟦️.ts`

### Tests

New suite `publication-observe` (19 tests): fixture journeys through the real launcher body, real probe fingerprints and real private snapshots against a temporary publication (newer publication swaps, same fingerprint swaps nothing, incomplete publication swaps nothing, incomplete then complete swaps once, two newer publications swap in order, crash restages newest, crash with incomplete newest keeps the snapshot, crash without news reuses it, crash after a swap uses the swapped snapshot); an independent SHA-256 digest oracle over the complete publications; completeness table checked against an independent `existsSync` oracle; real fs watch (replaced directory, abort stops it) and poll-only watch.

Before (baseline) / after, `repo test-file`:

| Suite | Before | After |
|---|---|---|
| gateway `📡️stdio/🚪️gateway/🧪️tests` | 71 pass | 71 pass |
| `🧪️tests/🔭️publication-revalidate` | 9 pass | 9 pass |
| `📡️stdio/🏗️staging/🧪️tests` | 36 pass | 36 pass |
| `🏗️staging/🧪️tests/🧾️publication` | 24 pass | 24 pass |
| `📦️binary/🧹️temporary/🧪️tests` | 6 pass | 6 pass |
| `🧪️tests/🔭️publication-observe` (new) | n/a | 19 pass |

No cargo was run; no typecheck was run.
