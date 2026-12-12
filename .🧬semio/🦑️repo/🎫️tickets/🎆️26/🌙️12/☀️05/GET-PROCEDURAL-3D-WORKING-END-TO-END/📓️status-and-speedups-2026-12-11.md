# Status and Speed-ups: Procedural 3D End to End (2026-12-11, 12:55)

## Progress

| Area | State |
|---|---|
| Browser journeys (8 × en/de) | 3/8 pass in both locales: mount, examples, inspection. 5/8 blocked by a single cause, the store-replacement stall. |
| Store-replacement stall | **Root cause proven, fix in, law green.** `payload_page_granted` survived across maintenance passes, so `begin_staged_page_funded` refused forever and admission spun with zero progress until the 30 s idle fault. Fix: `StepContext::renew_payload_page_grant`, called at the entry of `maintenance_unit_step`. Details: `📓️store-replacement-stall.md`. |
| Rebuild with fix | flow ✔ (12:10), math ✔ (12:30), brep interrupted at 12:50 by the session restart. Resumed: brep, then generation3d chain, then journeys. |
| Host capacity (unrelated, fundamental) | Fixed. A lone large unit (brep 4.2 GB) could never be admitted: the light lane (2 GB) stayed held while idle. It now borrows the idle lane (`lane-loan`) in both the TS and Rust mirrors. The status and waiting lines print every term and add up. The native binary has been rebuilt. 164/164 host-capacity tests pass. `📓️capacity-spare-arithmetic.md` |
| Fleet convergence | All local work is backed up (4.9 GB) and classified (237 new / 75 same / 91 re-apply / 34 three-way / 2 manual). Post-backup edits of listed paths go to `fleet-convergence-post-backup-edits.list`. **Blocked on the coordinator:** `repo replica retire g1-m02 --undo` must be run from another machine. `📓️fleet-convergence.md` |

## Expected finish
- brep rebuild about 15–25 min, generation3d chain about 20–25 min, then 16 journey runs about 20 min.
- **About 1–1.5 h to all 8 journeys green**, unless the live run exposes a second defect. The candidate for one is the raw node names `Math.vector` / `Brep.curve.polygon` seen earlier, which may mean the extensions are registered stale.
- Ticket close follows the journeys.
- Fleet convergence finishes only after the undo. The merge itself then takes about 30 min.

## Problems faced and fixed this session
- **Disk:** ENOSPC corrupted the sparse Rust image (APFS). Recreated it, and made GC repair best-effort, resilient to ENOTEMPTY, and image-integrity checked with regrow.
- **Products image:** full at 4 GiB. Grown to 12 GiB; growing now detaches nested images.
- **Store-replacement stall:** a worker admission livelock (see above).
- **Host capacity:**
  - A lone heavy unit was starved forever. Fixed with the lane loan.
  - Misleading spare arithmetic, and the native status read floats as ints.
  - 4 stale or broken tests fixed: session cap, liveness injection, followup fixture, leaked-images frozen clock.
- **Builds waiting on themselves:** an outer `repo capacity run` grant smaller than the inner unit left the build waiting on itself until its 90 min deadline. The ticket scripts no longer do that.
- **Journey matrix:** pattern targets, bounds and edit/undo rows fixed. Preflight facets (`none`), cargo lock refresh and offline fetch fixed.
- **Fleet:** the cause of the retirement (an empty local register gave the stale-base guard no base) was diagnosed, with zero work lost.
- **Agent hygiene incident:** one agent deleted the shared `🗑️generated` folder while another was writing to it. Recreated it, and nothing was lost beyond logs.

## Resource usage: honest answer
Not saturated, and that is deliberate. **Memory, not CPU, is the binding constraint**:
- 16 GiB host, a 3.3 GB floor, a 2 GB lane and up to 1.2 GB pressure charge leave about 3–5 GB for builds.
- Single units need up to 4.2 GB (brep) and 2–3 GB (plugin test units).
- Two heavy builds at once swap the host to a standstill and get cancelled by the warden.

So heavy builds run strictly one at a time, and agents parallelise only the non-heavy work: analysis, tests, docs. The other 50+ fleet machines cannot be used from here, because this machine is retired from the replica and fleet runs require the shared tree. That is the largest lost capacity.

## Long-term speed-ups (ranked by payoff)
1. **Remote build execution and shared artifact cache across the fleet.** Each machine rebuilds flow, 9 extensions, 2 playbooks and generation3d for any framework edit, which costs about 3 h of cascade on this host. A content-addressed fleet cache keyed on unit inputs, already half present as `stage cache 0 local / 0 fleet hit(s)`, plus remote execution on big-memory machines would cut this to minutes. Make fleet hit rate a tracked metric, and treat 0 hits as an alarm.
2. **Break the rebuild cascade.** A framework edit invalidates every downstream wasm component because they statically link the framework.
   - Split the framework into stable ABI crates, or a shared wasm component that the extensions import.
   - Make `repo affected` compute the true minimal rebuild set.
   - Target: an edit in `🪜️maintenance-ladder` rebuilds one crate, not 13 products.
3. **Carve the giant units.** The warden already reports units above their ceiling ("carve it along the domain taxonomy"): brep component 4.2 GB, plugin test binaries 2–3 GB, hub flow viewer 1.6 GB. Splitting them lowers peak memory, enables parallelism on 16 GB hosts, and speeds incremental builds. Enforce the ceiling in CI rather than only warning.
4. **Headless repro harness for the plugin runtime.** The stall took hours because the only reproduction was a browser journey after a 1–3 h rebuild. The law written today (`worker_admission_reaches_its_session_without_a_renewed_page_grant`) reproduces it in a cargo test. Invest in a native, non-wasm driver of the document runtime with structured progress traces, so runtime liveness bugs are found by `cargo test` in minutes. Add a generic **no-progress detector law**: any admission or maintenance loop that returns zero progress N times in a row fails the test, with the phase dumped.
5. **Fleet convergence safety.**
   - The stale-base guard must refuse to publish when the local register is empty.
   - Retirement should auto-quarantine with a self-service, verified undo instead of needing a coordinator.
   - The daemon's self-update must not depend on the stale tree it refuses to apply.
   - A retired machine currently can neither use fleet builds nor receive fixes: that is a single point of failure for agent throughput.
6. **Shared-folder hygiene for agents.** Give each agent its own `🗑️generated/<agent>` subfolder, and let only the ticket close remove `🗑️generated`. A `repo` command (`repo ticket scratch`) should hand out these paths, so cleanup can never delete another agent's live output.
7. **Capacity planning that agents can read.** Agents waste hours on waits that can never be admitted.
   - `repo capacity run` should refuse at once when the requested grant is below the largest declared unit of the wrapped command, or when the request can never fit even after draining.
   - It should print the remedy, as the waiting line now does.
   - Publish per-unit peak memory (already measured) as a planner input for agents.
8. **Bigger build hosts for the heavy lane.** A few 64 GB fleet nodes dedicated to wasm and component builds, used via remote execution, would remove the one-heavy-build-at-a-time limit on 16 GB laptops.
