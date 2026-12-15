# Lease order violations on the published-executable path

## Symptom
`repo leases status` reported 10 recurring order violations: while `artifact:<store>/published/<hash>/release` (artifact, rank 6) is held SHARED, the code requests `semio.cargo.{store-lease,build-lease,custody-lease,target-store}/v1`, `cargo-target-recipe-v1`, `cargo-preparation:<snapshot>/w` (rank 2), `semio.compiler.host-capacity/v1` and `semio.compiler.cpu-picker/v1` (rank 3).

## Root cause
`withRepositoryPublishedCargoExecutableV1` (`🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🏗️native-build/📥️published/🟦️.ts`) holds a shared `artifact:<published dir>` lease for the whole run of the published binary. That binary is itself a build tool (`repo run @semio-tech/framework-os-mcp-rs:build`) whose child process requests Cargo, capacity and preparation leases under the inherited hold. The consumer cannot acquire those first (the child decides what it builds), so reordering acquisition is impossible; releasing the hold would drop the guard against replacement while it runs (weakening exclusivity).

The hold is not a deadlock hazard: every exclusive request for a published executable (`publishExecutableV1` in `📤️publication/🟦️.ts`) is a non-waiting try-lock (timeout 0, back off, retry), so nobody waits for the shared hold and no cycle can close. The policy lacked a way to say so.

## Fix (schema-first)
- Schema `🔒️leases/🧭️order/🧬️schema/🔣️.json`: new edge binding `held-shared-segment` (`fromPrefix`, `segment`).
- Contract type and `edgeAllowed` in `🧭️order/📋️contract/🟦️.ts` and `🧭️order/🟦️.ts`: the edge applies only to a SHARED hold whose resource starts with the prefix and contains the segment.
- `🧭️order/🔣️policy.json`: three bilingual edges `artifact -> cargo-coordination | cargo-custody | compiler-capacity` bound to `artifact:` + `/published/`. Exclusive holds, other artifact paths, and every other class (graph, toolchain, namespace, ...) still order; cycle detection is unchanged and still enforced.
- Exclusivity of the lease itself is untouched.

## Law test
`🧭️order/🧪️tests/🟦️.ts` plus fixture `🧪️tests/🧫️fixtures/📤️published-executable/🔣️.json` (six acquisition sequences: consumer runs a build, publisher in rank order, exclusive published hold still orders, other artifact shared hold still orders, exemption limited to cargo/capacity, released before cargo work) replayed through `checkLeaseOrderV1` and through an independent Python replay (`🐍️.py`) of the authored policy. A third test pins the declared edges, binding and bilingual reasons, and the closed schema.

## Results (repo test-file)
- resource-lease-order: 81 pass before (baseline, derived: 89 total minus 8 added) -> 89 pass, 0 fail after.
- leases status 4/4, resource-lease-admission 17/17 pass. Fairness suite: see final report.
- No cargo run. Live `repo leases status` lists past violations until the registry prunes them; new runs from the updated policy no longer record them.
