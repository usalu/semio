# Snapshot inventory stdin EPERM

The warning from ordinary `repo run` is the catch around snapshot acquisition. `snapshotNativeFingerprintsV1` calls the inventory worker's `observe` in `📸️snapshot/📋️inventory/🟦️.ts`, which uses Bun's `node:child_process.spawn` with piped stdin and sends JSON through `command.stdin.end(input)`. Calling this function directly with an empty `/tmp` inventory and the installed repo executable reproduces `EPERM: operation not permitted, write`. A minimal Bun Node-compatible `spawn('/bin/cat')` piped stdin also fails with EPERM.

A minimal `Bun.spawn(['/bin/cat'], {stdin: Buffer.from('hello'), stdout: 'pipe', stderr: 'ignore'})` returns `hello` with exit 0. `Bun.spawn` with writable `stdin: 'pipe'` also fails, so a preloaded byte input is the evidenced route here, subject to preserving timeout, abort, output bounds and process settlement. The existing owned execution adapter already uses Bun spawn with byte-array input. Snapshot native copy, manifest and general worker calls also use piped stdin; they may need analogous treatment if reached, but were not individually proven by this investigation.

Run `20261220T045939983Z-2-rk8u2r` remained in the install wait when inspected; it was not restarted. No source was changed.

## Inventory transport fix

The inventory worker now uses preloaded byte stdin with Bun.spawn; Node retains child_process.spawn and piped stdin. Both feed the same bounded streaming parser and retain cancellation, termination, timeout and missing-executable handling. The real installed native worker inventory suite changed from 0/4 (EPERM) to 4/4 passing (60 assertions): full inventory, capture, delta, cancellation, missing worker and pre-abort. A direct Node 24 native inventory observation also passed. Other snapshot worker transports were not changed or validated here; a complete ordinary repo run has not been reverified.
