fixed 8 (precheck OK), left 3 (OPS2b, CW1a2, F3b7b). No stage dropped. Tool: T/🧰️scripts/RS95-restage.py (in-place 3-way onto the simulated chain state), RS95-pick.py, RS95-lock.py (Cargo.lock union), RS79-tok.py (token merge).
Proof: precheck on the full queue prints OK for LT2d FO1e CL2c F3f SC1s2g FX5b2 FI1 GS1c. `repo stage typecheck` on FO1e was started but had not finished under host load; no tsc/test proof for any stage.

- LT2d: fixed. conflict in sealed trampoline merged token-wise; catalog.json hunk resolved to live (live no longer has a `check` operation row, so the stage's `needs` line on it is moot). Precheck OK. Risk: confirm the stage adds `needs` to every other row.
- FO1e: fixed. client/🟦️.ts token merge on live. OK.
- CL2c: fixed. capacity/🟦️.ts imports unioned (stage's readTestWorkerPolicyV1/readCargoUnitsHintV1 plus live's cargoGrantFloorV1/sizeGateRequestV1), run/🟦️.ts token merge. OK.
- F3f: fixed. foundation Cargo.lock merged. OK.
- SC1s2g: fixed. frozen conflict merged; snapshot chain conflict cleared. OK.
- FX5b2: fixed. icon codegen test takes the stage's bun:test form over live's vitest describe/it; the projection edit is already identical on live. OK.
- FI1: fixed. both format-stamps conflicts merged. OK.
- GS1c: fixed. memo conflict merged. OK.
- CW1a2: left. cargo/🟦️.ts and custody/🟦️.ts now sit on GP1a's cargoManifestAdmissionV1 (manifest outside every admitted root is refused), which overlaps the stage's goal (external workspace root with `source`). Needs a design decision with the GP1a owner (GP1a is not in this lane): either the stage re-derives on admission's `{base,path}` or it is dropped as covered.
- OPS2b: left. no-base: five base blobs (content, admission, offload, cas schema, remote-cache server) are missing and not recoverable from the stage dir; the stage also chains on OPS1a, FO1e and CS1b. Re-derive the 507 host-reserve / store-full-memo edit onto live after FO1e and CS1b land.
- F3b7b: left. Direct conflicts are resolved (foundation, model and layout Cargo.lock unions plus Rust/TS hunks), but 60 chain-conflicts remain against F3b6b, whose own chain (F3b1b..F3b5, RS90 group) is not OK. Rebase onto F3b6b once RS90 fixes F3b1b.
