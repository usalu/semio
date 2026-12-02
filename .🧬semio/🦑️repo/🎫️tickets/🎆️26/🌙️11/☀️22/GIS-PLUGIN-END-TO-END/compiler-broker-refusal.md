# Compiler broker refused connections while alive

## Symptom
During a long `repo cargo ... check -j 2` (2026-11-30 17:45) every rustc-wrapper call failed with
`compiler broker admission failed at .../semio-broker-87657-3f402a44eafd.sock after up to 5 attempts: Connection refused (os error 61)`
while the broker (inside the `repo cargo` launcher, pid 87657) lived. Before that: `the compile slot stayed taken for 660 s`.
Stale `semio-broker-*.sock` files of earlier days stayed in the temp directory (22 found, removed by the fix at first start).

## Cause
The broker (`startAdmissionBrokerV1`, `native-build/admission/🟦️.ts`) bound its Unix socket once and never looked at it again:
- no `error`/`close` handler on the `net.Server`, no check that the socket file still exists, no probe of its own endpoint.
  A listener that stops, or a socket file that vanishes or is replaced, leaves the process alive and the endpoint dead: macOS answers
  `ECONNREFUSED` for a socket file nobody listens on, and the wrapper's `ConnectionRefused` is retried only for about 29 s
  (2+4+8+15 s pauses), then fatal for every unit.
- the listener used the default backlog; macOS refuses (not queues) connections beyond `kern.ipc.somaxconn` = 128. Reproduced with bun 1.4.2:
  a server whose loop is blocked for 8 s answers 300 simultaneous connects with 177 x `ECONNREFUSED`, 123 pending (scratch `broker-exp2-*.ts`).
  Any long synchronous stretch of the launcher (the broker shares the launcher's event loop) turns a burst of wrappers into refusals.
- socket files of killed brokers were never removed (the disk-recovery sweep deliberately skips sockets).
The live process was gone when investigated (no `sample`/`lsof` possible), so which of the first two ended the listener on 17:45 is not provable; both are closed.
The `compile slot stayed taken` notice is a consequence: the unit-cache wrapper holds its slot while it waits for admission (up to 5 x 180 s silence),
the 600 s limit then lets it proceed slot-less. No slot leak was found; releasing on every path is already covered by `unit-cache/🧪️tests/🪢️wedge`.

## Fix
- `Policy.bounds`: `listenerCheckMilliseconds` 5000, `listenerProbeMilliseconds` 3000, `backlog` 1024 (schema-first, documented).
- Broker keeps its listener alive: error/close handlers plus a timer that checks `server.listening`, the socket file and a self-probe
  connection; on any failure it replaces the server on the same endpoint (`rmSync` + new `listen`), logging a typed en/de notice
  (`Messages.listener.reopened`). Scheduler retries (29 s) outlast check + probe (8 s), so waiting wrappers reconnect.
- `listen({path, backlog})` with 1024.
- Stale sockets: `staleBrokerEndpointsV1` / `removeStaleBrokerEndpointsV1` remove `semio-broker-<pid>-<id>.sock` of dead pids in `tmpdir()` and `/tmp` at broker start (`Messages.listener.stale`).
- Rust scheduler: `unreachable_broker` gives a typed en/de final error (broker ended or did not answer) instead of a bare OS error. Not compiled (no cargo builds by instruction).

## Tests
`native-build/admission/🧪️tests/🔌️listener/🟦️.ts` with case JSON `🔣️.json`: stale-name selection, directory sweep, name round trip,
endpoint file vanished / replaced by a dead file -> broker accepts again with en+de notice, close removes the endpoint,
messages in both languages, retry window > check + probe. Run with bun directly: 7 pass. `⌛️deadlines` and `⏳️waits` pass;
`🪆️parent` has 3 failures about headroom/refusal verdicts (`wait` true instead of false), unrelated to the listener (not investigated).
