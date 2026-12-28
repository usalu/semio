# Graph capacity handover

During descriptor run `20261227T012200764Z-69191-wpa0gy`, the lease snapshot showed graph host PID 67714 holding a 3646 MiB graph-plan reservation (4660 MiB observed) and a 1067 MiB interactive-service reservation while asking to grow the graph-plan grant to 5788 MiB. The host reported one running plan and zero waiting plans; its child held graph facts and exclusive scope leases. Admission reported negative 1331 MiB headroom and the warden was in danger. No lease wait-for cycle appeared. This was not an idle completed grant that could safely be retired.

The run subsequently reported a partial 132 MiB grant against the 2142 MiB growth request and advanced from two to three durable owner checkpoints. That demonstrates sanctioned partial capacity admission and progress at that point, not a proven permanent self-admission deadlock. It does not guarantee future progress under pressure. No safe operation to release an idle completed grant during this active plan was identified; `repo service host stop` drains the running request and is not an idle release. The documented `--graph-policy=current` applies to read-only graph queries and is not established as a substitute for this fresh descriptor plan. No process or capacity state was changed.

## Compiler admission sample

The later live `repo capacity status --json --summary` sample showed 5005 MiB available, 2457 MiB floor, 21 grants, 1 waiting request, and -1593 MiB headroom. The charges view showed 2925 MiB unrealized commitments; a separate snapshot had 10,068 MiB committed. The status rows change while jobs run. The release graph command PID 91149 subsequently requested a 2304 MiB `cargo-growth` grant, while the separate 3798 MiB request was tied to grant `12b93036ab7cbfb2544a72d1cad5c46c` and PID 2140, not the release graph owner. The prototype descriptor PID 66780 held active growth grants, and release component PID 61757 was observed at `semio.compiler.host-capacity/v1`.

The detailed capacity sample returned empty `unitWaits` and `idleGrants`; it does not identify a measured per-unit peak or demonstrate an oversized estimate, scope mismatch, stale grant, or safely releasable completed grant. Its queue named running Block describe and browser-tools owners among blockers. The documented capacity policy accounts for free memory, floor, swap, pressure, commitments and fairness; capacity adjustment options apply to new requests, not safely resizing these existing owners. No supported change to advance the live jobs without weakening guards or interfering with owners was identified. No process, capacity setting, profile or source was changed.

## Native release binary estimate

The Native broker keys observations by package and crate, target, effective profile/LTO, codegen units and crate types. A primary native `bin` link is a strict Native final. When exact-key history is absent, its `predict` path takes the maximum of the ordinary forecast and the unit budget if no authored exact package/bin peak exists, even when sibling evidence is available. The ceiling policy classifies `bin` as a final and the 16 GiB worker class declares 4096 MiB for a final. Neither `semio-native-transpile` nor `semio-plugin-describe` appears in the authored cargo unit peak classes. This explains a 4096 MiB strict cold-link budget; it is not a measurement of the transpiler release binary.

The reported 689 MiB RSS / 115 MiB charged completion is an observation of the different descriptor binary, and the ~292 MiB transpiler observations are prototype builds, not a current release measurement. The broker may use matching sibling history for ordinary forecast only when family LTO and codegen-unit identity match; that does not remove the strict no-exact-history budget floor. No supported control was found to safely revise this existing gate without changing identity or weakening host guards. No compile, process control, source or policy mutation was performed.

## Unobserved Cargo grant

For the sampled grant `71460f746b1949e126a476504f44d3e1` (PID 98556), `repo capacity status --charges` showed 2897 MiB reserved and fully unrealized, with null credited usage. Its current-format grant row had no `.stats` or `.ladder` sidecar, so the status reader has no owner tree observation to merge. The reader deliberately keeps the row unchanged when the sidecar is missing or malformed. A resident-tree fallback can annotate a positively identified process tree; if identity or table evidence is unavailable it keeps the booking. This audit cannot establish why this owner has no stats or whether the fallback observed it.

The same grant carries `unitPeakMegabytes=5852`. The current `unitPeakHostMegabytesV1` policy floors a non-quiet grant at its recorded peak plus margin, capped by its reservation: here that floor alone is the full 2897 MiB. Idle peak shedding is limited to an idle grant without a waiting growth; the status showed no idle grant, and the coordinator observed a live rustc descendant. Thus its full reservation is consistent with the authored policy even with a smaller resident sample. This does not establish a stale ownership or sampling defect. No safe supported repair to the active grant was established; no process, ledger or policy was changed.

## Native link contention sample

In the read-only sample after the reported CAD and Block growth waits, the CAD grant `71460f…` and its waiter were no longer in the live capacity ledger; the sample alone does not establish CAD's outcome. Block PID 61757 still held its 768 MiB root and requested 3328 MiB growth. Evaluation showed 1702 MiB headroom and 1626 MiB shortfall, with no reported deadlock cycles or idle grants. Thus the sampled state is not a two-parent wait; future admission still depends on host changes.

Hypothetically releasing the entire 768 MiB Block root at that sample would leave roughly 858 MiB short before other changes, and releasing that parent also abandons its own growth request. The public capacity CLI offers status and new requests, not a way to lend an active root while preserving a nested borrow. The release descriptor selection requires the exact source and artifact borrow to remain live. No supported retry preserving the active cut and emitter was established. No process, ledger or capacity policy was altered.

## Cargo unit-hashes lease follow-up

After the reported PID 88937 / child 60347 pause, read-only lease and fleet status no longer listed either as a holder or waiter; a process-existence check returned ESRCH for both. This later sample cannot establish whether the prior lease completed, failed, or waited for disk or startup. The owning receipt is needed for its terminal outcome. No record, process, lease or store was changed.

## Guest final forecast

The fleet-jobs planner chooses local and remote compile slots; zero fleet slots in that plan is not itself a per-unit refusal. The actual broker separately evaluates parent allowance, physical memory and warden state. At the sampled capacity status, unitWaits was empty, so no Block final wait was yet demonstrated. The cold component-final policy is 6,144 MiB, or 3,072 MiB for no-LTO lean, until at least three comparable component samples.

The known current compiler history root sibling components/build-telemetry/units.jsonl was 4,874,149 bytes and contained no row naming both semio_hub_block_component and wasm32-wasip2; the local units-darwin-arm64.jsonl was absent. This bounded observation does not rule out history in other roots and does not establish a current release measurement. No build, policy or process changed.
