# Machine-State Relocation Breaks Existing macOS Checkouts (2026-12-05)

## Observation

An uncommitted live change, made 2026-12-05 09:53 from another machine with no ticket found, adds `machineStateDefaultDirectoryV1` / `machineStateDeclareV1` in `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts` and the `stateFolder` schema keys, wired into `🚪️door/📜️script.ts`. A checkout inside a macOS protected folder (`~/Documents`, …) without a declared `SEMIO_MACHINE_STATE_DIRECTORY` now defaults to `~/Library/Caches/semio/state/<hash>`.

On g1-m01 the checkout is `/Users/ueli/Documents/semio`, and all provisioned state (images `.cache/b/*/fixed.dmg`, stores, leases) lives in its `.cache`. The Play release then failed at once:

`ENOENT: no such file or directory, lstat '/Users/ueli/Library/Caches/semio/state/3f08bbea/b'`

No migration or provisioning moves the existing state, and the 25 GB free disk cannot hold a second copy of about 180 GB.

## Mitigation used

The release runner (`run-release-retry.sh`) exports `SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Documents/semio/.cache`. That is the machine declaration the new code honours ("a declaration of the machine is never overridden").

## Needed from the change owner

Decide, schema-first, how a machine with provisioned state in its checkout `.cache` selects its state: an explicit per-machine declaration file, or detection of an already provisioned `.cache`. Long-lived daemons (replica supervisor, graph service, warden) must resolve the same directory, or they will diverge after their next reload.

## Fix (2026-12-05, detection of provisioned state)

Schema `Protection.provisioned` = `[".cache","b"]`: a protected checkout whose own `<root>/.cache/b` is a real directory keeps its state; the relocation default applies only to fresh checkouts.

- TS: `machineStateProvisionedV1(root)` in `🏠️machine-state/🟦️.ts`; `machineStateDeclareV1` returns `undefined` (declares nothing) for a provisioned checkout.
- Go: `machineStateProvisioned` in `🚀️launcher/📦️packages/🐹️go/🧭️workspace-root/🐹️.go`; `MachinePath` skips the default for a provisioned checkout.
- Test: `🧪️tests/🛡️protection.test.ts`, "a protected checkout that already holds provisioned state keeps it" (fresh → default, with `.cache/b` → no declaration).

Not run yet (process hold during the release): `repo test` of the machine-state tests and the Go launcher build. The release runner's explicit `SEMIO_MACHINE_STATE_DIRECTORY` stays valid and can be dropped once these pass.
- Fixture: `🧫️fixtures/protection.json` gains `provisioned` cases (no `.cache`, `.cache` only, `.cache/b` dir, `.cache/b` file, other partition); the TS test and the Python oracle `🐍️protection.py` both read them. Oracle run: `python3 -I 🐍️protection.py` exit 0.
