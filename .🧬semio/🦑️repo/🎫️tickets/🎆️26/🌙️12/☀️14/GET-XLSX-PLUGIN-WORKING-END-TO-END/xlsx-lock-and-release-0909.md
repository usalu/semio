# Frozen lock membership and local release graph

Repository preflight refused six Bun dependency scopes because their lockfiles still named the Rust PointPlot crate as a JavaScript workspace. The live crate contains its Cargo manifest. Its JavaScript manifest is absent from the local tree, HEAD and two independently queried replicas. No live JavaScript package manifest depends on `@semio-tech/ui-point-plot-rs`.

The six lockfiles now omit exactly that workspace and its resolution. Their parsed structures were compared before and after each change in `20261228T090745144Z-16756-pikve0`; every other entry stayed identical. The full managed preflight then completed with zero build graph errors or warnings. The Rust PointPlot crate and Cargo files were preserved.

The release graph completed all 865 owner records and expanded 4,629 input closures. It sealed a local graph. Fleet publication reached its deadline, after which the existing build continued on the local backend. The old Pages checksum was verified again and no candidate build had appeared yet. The local follow-up graph read checked more than 5.18 million memo rows and then requested a larger host reservation.

The separate read-only native catalogue query refused the missing fixed Rust image in `20261228T090313147Z-5844-lowyk8`. Cache status in `20261228T090352774Z-7489-2kwtbd` confirmed that the primary Rust image was absent. The compiler unit cache's mounted funded stage image is distinct. The managed TypeScript build remains active. Two blocker-service attempts returned a corrupt remote event log and could not record the native catalogue finding there.

The resident service log identifies the terminal failure from the first release. At 09:09:25 UTC it recorded `plan-grant-unfundable` for request `6eae23fd`: a follow-up graph read required at least 5,543 MB, and the release execution grant supplied 2,048 MB. The original managed run `20261228T063616974Z-42761-2dbt8i` exited 1 after reporting 30 stale planned tasks. It produced no new release artifact. I started `20261228T091223315Z-27074-ljg28q` against current sources with optional graph fleet exchange disabled. It captured 211,719 files and entered its first local capacity wait. The Pages checkout still has the old receipt.

The retry passed its command gates and acquired a graph slice worker. At 09:23 UTC the service reported worker 32068 and one in-flight request. It had 21 new durable owner checkpoints in the CLI progress. The six browser entry points resolved through 2,081 live files with zero faults or unresolved imports. The registry-provisioned dependency ensure command `20261228T091601667Z-35209-yhq4q9` found the exact stale root Bun receipt, preserved the existing source and reached the new workspace dependency stage. This prepares the release to execute against the corrected lockfiles.

The native graph doctor still refused the absent Rust image. I started its prescribed `repo tools setup all` repair in `20261228T091655553Z-37254-o7k4de` and moved that exact 1,024 MB request to top priority in `20261228T092135249Z-47614-f850da`. Free space was 26.9 GB on the host, 3.78 GB on the graph image and 24.5 GB on the product image. Process and lease doctor proposed zero safe repairs. The fleet dry run for leaked processes had no owner result. The ready-labelled Darwin workers g1-m07 and g1-m15 were refusing on current headroom, and g1-m17 and g1-m22 had native readiness failures. No new fleet build was submitted.

## Original failure recovered

The scheduler task log `3f200b121f1587501479b7226b8700aa297895a3d592248cb10073cca879191a.log` recorded the initial command failure at 09:01:29 UTC. The fault file `.cache/f/faults/c7062190.log` from the exact same instant names the same six stale PointPlot lock memberships as the later independent preflight fault `381857a5`. The initial execution failed before compilation. The 09:09 memory refusal was the subsequent automatic replan, which explains why the top-level terminal line only named execution and pointed above. The lock repair already addresses the original refusal. Explicit dependency ensure is still regenerating the installed receipts while the fresh release plans. No increase to the normal grant has been applied.

## Local dependency refresh

The first refresh's teaching scope wrote a fleet publication event for a 508,457,861-byte install after checking installed paths. About fourteen minutes elapsed without another stage. Its main process spent roughly 19 CPU seconds over the preceding thirteen minutes, with a Bun pool sample in a filesystem stat. The state of the particular shared-store operation was inconclusive.

I cancelled that owned refresh at 10:28 UTC. Run `20261228T091601667Z-35209-yhq4q9` ended with code 130 and the command confirmed its leases were released. The local doctor still had six older frozen-lock receipts before cancellation. The separate release planner continued, reclaimed part of its request just after the cancellation and had validated more than 1.4 million memo rows on its current pass.

The retry uses the documented `SEMIO_FLEET_FETCH=off repo --tool=semio --language=en dependencies ensure` path. Its fleet context disables optional remote and shared install caching while the repository retains its ordinary installed-tree verification, frozen locks and publication gates. The local dependency generation remains pending.

## Verified local publication

The local retry completed with exit 0 in `20261228T102756491Z-22380-lk5gjn`. It reused the locally installed generations, replaced their changed bindings and finished preservation and ownership verification. A separate `repo --language=en doctor --only=dependencies --json` returned `ok` with zero findings. All six warnings about the frozen lock receipts are cleared.

The active XLSX release `20261228T103238925Z-32972-4uvxuj` continues graph inference. It will consume the current dependency generation when it executes the live build. A fresh release receipt and its browser matrix are still pending.
