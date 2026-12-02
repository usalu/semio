# Final-link ceiling: the grant governs, the ceiling is a carving signal

## Root cause
The warden cancel of `semio_hub_sourcing_component|wasm32-wasip2` (4824 MB, grant 3800 MB) had two stacked causes:
1. The generic ceiling of the unit's kind (final link 4096 MB, unit not on the carving list) was a kill rule: `decideHostWardenV1` cancelled any over-ceiling unit at level danger with `mayCancel` (swap busy 290 MB/s), whatever grant the unit ran under.
2. The grant was a hand-typed guess below the measured peak (`--memory=3800`; the retry script default was 5120), so the grant law (`grantOver`, 1024 MB above the grant) also applied. Nothing ever asked the gate for the measured final-link peak.
Plain cargo (`NATIVE=1`) bypasses the unit scheduler, so the unit ledger (`units-darwin-arm64.jsonl`) holds no row for the sourcing finals (checked: none), and cancelled plain-cargo links are never recorded. The only durable measurement is the warden log, so it is now recorded in policy.

`semio_hub_sourcing_viewer_app|wasm32-wasip2`: the carving entry (measured 2600, budget 2860) is NOT lost. It is in HEAD (commit of 2026-11-30 03:35) and in the working tree, next to the editor app entry and the host-target entries. The 2334 MB cancel line in `warden.log` predates it or ran against a warden that had not yet re-read the policy (the warden restarted at 15:31 after my edit). 2334 MB is below 2860 MB, so with the entry present it is not reported. No change needed.

## Decision
(a) implemented in both halves, (b) not measurable (no wasm builds allowed), (c) proposed only.

### (a1) The grant governs (warden law)
`🛡️warden/🟦️.ts` (`decideHostWardenV1`): `exceeds` is the old signal (over the ceiling); `over` (the kill rule) is `exceeds` and no grant. A granted unit over its ceiling is only reported (`report`/`ceiling`, the carving signal stays); it is cancelled only by the grant law (above its grant while the host is not spare) or as an ordinary victim when the host really lacks memory (`danger`), never for the ceiling of its kind. Ungranted units behave as before (cancelled at danger with `mayCancel`). The independent oracle `🧪️tests/🐍️.py` mirrors it (and now also mirrors the `mayCancel` gate the TypeScript law already had).

### (a2) The gate asks for the measured peak
- Policy `unitCeiling.finalLinks` (schema `🎟️admission/🧬️schema/🔣️.json`, description updated): closed list of final links measured above the final budget: `semio_hub_sourcing_component` 4824 -> grant 5307, `..._beams_component` 4221 -> 4644, `..._slabs_component` 4196 -> 4616, `..._windows_component` 4116 -> 4528 (grant = ceil(measured x 1.1), all `wasm32-wasip2`, action `split-component`). They are NOT on the carving list (the unit-ceiling pin on the sourcing closure is untouched).
- `🎟️admission/🏔️ceiling/🟦️.ts`: `CompileFinalLinkEntryV1`, `finalLinkOfUnitV1`, `unitGrantMegabytesV1` (max of the kind budget, the final-link grant, the carving budget, learned peak x 1.1); `🎟️admission/🟦️.ts`: `unitLearnedPeakMegabytesV1` (largest fresh ledger peak of crate and target) and the re-exports.
- `repo capacity run --unit=<crate>|<target>|<final|library>` (`🏗️build/🌡️host-capacity/⌨️command/🟦️.ts`, `unitSpec`): memory = max(`--memory`, unit grant); the ledger enters through the optional `unitHistory` port of the command context (the CLI does not feed it yet: the cargo store root that holds the ledger is per cargo store; the policy list covers the sourcing finals today).
- Ticket script `$T/rebuild-sourcing-retry.sh` passes `--unit="$base|wasm32-wasip2|final"`, so the hub final asks for 5307 MB automatically (floor `BUILD_MEMORY`, default 5120).

### (b) Reduce the peak (not measured, proposal)
Current effective prototype profile (`$T/native-profile.toml`): `opt-level=s`, `lto=off`, `codegen-units=16`, `debug=0`, `strip=symbols`, serial back end for finals (`-Z no-parallel-backend`). Candidates to measure by whoever may run a wasm build, one at a time on the hub component: `codegen-units=64` for the final crate only (smaller functions per module; serial back end peak follows the largest CGU), `opt-level=1` for the component crate (cut the codegen working set), `-Z share-generics=no` / `-C link-dead-code=off` checks. None applied: no data, and a profile change invalidates every dependency fingerprint.

### (c) Split (proposal only)
Cut `semio_hub_sourcing_component` along the domain taxonomy: it links the whole sourcing closure (curation 2.6 GB crate, editor and viewer apps 2.6 GB each, history/edits families). A hub component per surface (editor, viewer, history) shares the framework below them; each link then fits the 4096 MB final budget and the `finalLinks` entry leaves the list (same lifecycle rule as carving).

## Tests (run directly with the pinned bun: `repo capacity run` queued behind the fleet scheduler for more than 5 min; no wasm built)
- Warden `🛡️warden/🧪️tests/🟦️.ts`: 79 pass, 0 fail (new law test: granted final within grant reported at 3 host states, starved host sheds it as `danger` victim never `ceiling`, ungranted still `cancel`/`ceiling`, above grant ended by the grant law; 3 new fixture decisions in `🧪️tests/🧫️fixtures/🔣️.json` checked against the Python oracle).
- Unit ceiling `🎟️admission/🧪️tests/🧢️unit-ceiling/🟦️.ts`: 15 pass, 0 fail (new test: finalLinks closed, 10 percent cap, not carved, grant arithmetic, learned peak).
- `🌡️host-capacity/🧪️tests/🟦️.ts` (repo product): 21 pass, 0 fail (new test: `--unit` asks 5307 for the hub final despite `--memory=3800`, `--memory` is a floor, unknown final 4096, unknown library 1536, ledger port 5000 -> 5500, malformed spec refused).
- Admission growth test: 12 pass. Admission `🧪️tests/🟦️.ts` needs `SEMIO_TEST_ARTIFACT_DIR` (needs `repo test-file`), not run.

## Wasm needed
No for the fix itself. The coordinator's rebuild now asks for 5307 MB for the hub final; the warden (restarted 15:31) already runs the new law.

## Open items
- Capacity: the hub final needs 5307 MB of grant on a 16 GB host with a 2048 MB floor; the gate queues it until that much is free (a peer grant of 3500 MB held with about 60 to 529 MB observed was blocking at the time of writing). If it never fits, the unit is beyond this host: choose (c).
- `unitHistory` is not wired in the CLI (the policy list is the measured source); feed it from the shared store root when plain cargo records its units.
- Ceiling alarm text for a granted unit still says "carve it"; correct as a carving signal.
