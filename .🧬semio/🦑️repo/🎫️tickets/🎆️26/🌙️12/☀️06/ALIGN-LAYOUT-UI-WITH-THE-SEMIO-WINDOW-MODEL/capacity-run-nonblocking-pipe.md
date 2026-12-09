# `repo capacity run` children failed with EAGAIN on full pipes

## Root cause
- `repo capacity run` is a Bun front door that spawned the command (TS path `⌨️command/🟦️.ts`) or the Rust worker (physical path `⌨️command/🏃️run/🟦️.ts`) with `stdio:"inherit"`.
- Bun marks its own stdout/stderr `O_NONBLOCK` as soon as it writes to them (the `[capacity] admitted command` line does). With `cmd 2>&1 | file-or-pipe` the pipe is one open file description, so the flag is shared with the child. A full 64 KiB pipe then gives `EAGAIN` (os error 35) that Rust std (cargo, rustc) does not retry: output cut mid-stream, exit 101.
- Reproduced: child saw `O_NONBLOCK` True on fds 1 and 2 under `repo capacity run`, False when run directly or under bare Bun without a prior write; a Bun script that wrote one stderr line then spawned with inherit gave True, with piped stdio False. The cargo relay (`🏃️process/🟦️.ts`, cargoStreamingStatus) already documents and works around the same Bun behaviour; `capacity run` had no such protection.

## Fix
- New `⌨️command/🌊️relay/🟦️.ts` (`spawnBlockingStdioV1`): stdin inherited; stdout/stderr stay inherited only if they are a TTY (child keeps isatty), otherwise a fresh pipe with a blocking child end, piped into the parent's stream with backpressure. No flag is changed on shared fds.
- Both spawn sites use it and wait for `close` (not `exit`) so all output is drained before the exit code returns.

## Tests
- `host-capacity/🧪️tests/🌊️blocking-stdio/🟦️.ts` (+ `📜️driver.ts`): (1) 3 MB through a slow Writable via the relay, exit 0, exact byte count; (2) end to end, a Bun driver (stderr written first, so Bun's streams are non-blocking) runs `capacity run` on a node child writing 3 MB to a pipe read slowly: exit 0, byte-exact, no EAGAIN. The child writes with `fs.writeSync`, which throws EAGAIN on a non-blocking full pipe, so success proves it saw blocking stdio. With the relay reverted to inherit, test 2 hung (timed out) and test 1 failed.
- Existing suites `🧪️tests/🟦️.ts`, `🚪️root-command`, `🛑️cancellation`: 47 pass.

## Verification
- Promoted with `SEMIO_REPO_SEAL=promote`. After promotion: child reports `nonblock out/err: False False`; a 3 MB writer behind a 3 s-late reader delivered 3,003,123 bytes with exit 0.
