# 🏎️ Speed fixes after the first build (SPEED agent, 2026-12-24)

Nothing here was built as Rust or run in a browser. No gain is measured.

## Order

| # | patch | applies to | gain (all estimated) | risk | not compiled / not run |
|---|---|---|---|---|---|
| 1 | `01-quiet-drain-pace.patch` | second-build base `90a4284d8418` (`-p1 -F0`) | a guest stuck on `more-work` with no output: from about one core to at most about 10 % of one, 40 s after the last output | a computation silent for more than 15 s is slowed, at worst about tenfold after 40 s; it is never stopped | no `tsc`, no site build; the pace module's 2 bun tests pass, the edited drive only parses |
| 1' | `01-quiet-drain-pace.live.patch` | live tree instead of 1 (the live drive has a newer 300 s no-progress bound) | same | same | same |
| 2 | `02-census-one-projection.patch` | base and live | each node status census builds one blocked-port projection instead of one per node (quadratic to linear); small below about 50 nodes | low | Rust, patch and its allocation law never compiled; the law's factor 3 is chosen, not measured |
| 3 | `03-packed-manifest-offline.patch` | live only (the packed loader is not in the base) | no speed gain; a visit without a connection keeps loading instead of failing on the manifest probe | low | 10 loader tests pass in bun; the new one fails on the old loader |

Stage: `second-build/stage.sh <capture> <…>/speed-next/01-quiet-drain-pace.patch <…>/speed-next/02-census-one-projection.patch`.

## No patch, and why

- **Spin in the guest.** None of the park fixes of 12-13/14 is in the tree or in git history (`git log -S` finds no `ParkGate`, `typed_input_epoch` or park streak); every Worker-stage operation counts as runnable. `…/⚛️reactor/🔄️turn/🧪️tests/🅿️parked-owners` names them but is mounted nowhere. The only ring-park attempt that was tried in a browser deadlocked (`📓️slow-eval-cadence-1214.md`), and its successor design needs the spinning owner named first. Next: in the first build, idle, with `SEMIO_RUNTIME_DIAGNOSTICS`, read `more-work streak … sources=[…]`. Patch 1 is a host-side bound, not that fix. It only delays polls, so no wake-up can be lost.
- **Quiet resolve units.** `📓️hop-latency.md` found them to be real fold work, not a wait: there is nothing to park on. Batching inside `FlowResolveJobWork::step` changes paid-grant laws and cannot be checked without compiling.
- **Per-tick host rebuild.** Still there (`host_with_session` clones the snapshot). It is the subject of the running design (`speed-2d.md`, `speed-2d-design-review-3d.md`); a second warm-host patch would collide with it.
- **Repaint parse.** `repaint` still parses live and converged text and the census parses the live text again. One of three parses could be shared; not worth a signature change now.
- **Probe per core.** It is not per core: the loader keeps the manifest answer per worker realm. The base and the build being made have no packed loader at all.
- **Larger, outside this list:** `speed-3d.md` change 1 (many extension steps per turn) is, by its own estimate, the biggest lever on slider-to-preview.

## Size levers for a later build

Read: lean component profile is `opt-level s`, `codegen-units 16`, `lto off`; `debug-assertions` and `overflow-checks` follow the prototype mode. Recorded final link of the procedural component: 4 553 MB (budget 4 800 MB). Recorded rebuilds on this Mac: flow 62 min, the generation3d chain about 55 min.

| lever | recommendation | build cost on 16 GiB |
|---|---|---|
| assertions and overflow checks off for the served site | **Do first**, by building the served site in release mode (still lean); keep tests checked. Size and CPU gain unknown: measure one component both ways. | same link size class; a second profile, so one full component rebuild (hours) and its own cache |
| thin LTO for lean components | **Not yet.** Try it once, alone on the machine, on one component and record peak memory and size. A link already needs 4.6 GB without LTO. | unknown; memory is the risk |
| split procedural into 2D and 3D components | **Not yet.** It saves download and compile only for the first editor opened, costs a second final link and a composition change. First build one unstripped component to see how much of the 219 MB is 3D-only. | two smaller links instead of one; shared crates compile once |
