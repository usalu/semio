# Coordinator Rejoin on g1-m06

All times are UTC on 2026-12-11 unless another date is given.

## Worktree custody

Before restarting the worker, I captured a private local recovery archive of 12,434 worktree changes and tombstones. Each archive member was independently rehashed. Comparing the complete path and digest manifest against the worktree immediately before and after the restart returned zero differences. Active local workers briefly held source writes through that comparison and then resumed with fresh reads.

| Local recovery artifact under the ticket’s ignored generated directory | Contents | SHA-256 |
| --- | --- | --- |
| `workspace-recovery-20261211T020523Z.tar.gz` | 12,434 paths and tombstones, 43,324,150 compressed bytes | `fc1b98453e9ecef743708a8f9b0a75011dedfe2555476fb2d4d0b78cc1147f3d` |
| `coordinator-rejoin-20261211T020157Z.tar.gz` | 690 scoped Sourcing source and ticket files, 2,503,048 compressed bytes | `65a8d91baf9d33f1958b2d1f2f8b5d33d3c69d1cb1a1a23bf796ea06d8464f6c` |

## Replica restart and replay

At 02:07:42 I sent a graceful termination to the daemon child recorded in the verified lock. The installed supervisor replaced PID 51691 with PID 62410 at 02:07:51. The code seal moved from `cd66aaf92cfd` to `6e385a0d522d`. The store and mirror were reachable. The physical g1-m06 journal still showed its December 8 head at 02:13 while the g1-server and other journals were advancing. The local replica’s trust sample recorded failed rounds, so the earlier configuration convergence receipt does not prove that the local tree caught up.

The local replica rejects physical journal records from multiple origins because closed-schema validation rejects a `kind: "file"` field that those records carry. The live replica producer also emits that field while the local closed PutEvent schema rejects it. Separately, g1-m17 has malformed JSON. Existing-path publication is blocked by the replica’s store-ahead fence during unsuccessful catch-up. See [Fleet Journal Schema Recovery Audit](fleet-journal-schema-recovery-audit.md) for the concrete segment offsets and recovery limits.

The g1-server attestation read around 02:16 reported seal `84c349ad57e391701ad4862754dcf65742714ee711a0687cc3d3087b3605d9d3`. Its sealed code directory was absent at that observation. The public provisioning kit receipt names that same seal and was published at 02:07:34. The kit contains provisioning files, while the separate mounted code directory for that digest remained absent at 02:22. The publicly listed worktree bootstrap archive and snapshot predate the renewed coordinator activity. A current supported bridge receipt has not been verified. The normal replica status returned sync enabled and reported approximately 3.9 million server events behind. A later direct head probe around 02:28 confirmed that g1-m06 still had the same December 8 head while the coordinator and multiple peers had advanced. A newer g1-m03 replica source blob published in the journal gates writing the optional file-kind field on fleet reader capability. Its SHA-256 verified against the journal, and it remains in the ticket’s ignored generated directory for comparison. That file alone does not provide the rest of the sealed replica or resolve the malformed g1-m17 journal.

## Hub divergence

g1-m11’s latest observed Hub workspace manifest adds 13 XLSX members relative to its published base. Its matching lock adds 22 package rows and changes 6. The local manifest has a Sourcing Kit workspace dependency absent on the remote side. The two manifests differ by 63 workspace members, all of which reference crates absent from this local worktree. The local Hub input and the remote versions must remain in custody until their source trees reconcile. Replacing just the Hub manifest and lock here would reference unavailable members. The immutable shared base and remote blobs for both files were fetched read-only, SHA-256 verified and retained under the ticket’s ignored generated directory. No source was overwritten and no journal event was skipped. The Sourcing managed build continued on its retained exact source cut.

## Verified Coordinator Code Snapshot

The coordinator’s 02:07 code seal became visible on the mounted store by 02:32. All 2,644 files (29,731,939 declared bytes) matched their sealed lengths and SHA-256 digests. The verified sealed journal reader succeeds at the exact previously blocked g1-m19, g1-m03 and g1-server offsets, returning ordinary puts with the file-kind field. The independent malformed g1-m17 record still fails normal parsing. The new replica contains a bounded recovery path that preserves the exact corrupt line in quarantine before moving past it.

Local g1-m06 still starts the worktree supervisor through installed boot version 9. The verified snapshot has boot version 15 and a supervisor that consumes a checked sealed-run request. The installed version 9 and its currently starting worktree supervisor lack that handoff, so merely writing the request or repeating the original restart would leave the old code running. The worktree was left in custody while the supported bridge route was checked. The public bootstrap worktree image still reported its December 10 frontier. See [Fleet Sealed Upgrade Handoff Audit](fleet-sealed-upgrade-handoff-audit.md). A mounted-store scratch boot using the verified code reached its 25-second attestation deadline without a pass. It used the replica’s disposable smoke store with no live daemon handoff.

The post-restart delta archive `workspace-recovery-delta-20261211T024021Z.tar.gz` captures the workspace changes that accumulated during the subsequent browser and upgrade investigations. It contains 361 compared entries including path status and absence metadata, with all materialized members rehashed successfully and zero unstable reads. Its SHA-256 is `7dde8b1d31a000602544f9afe3dd7bb8e82ca5421bb9a9ea63c7d1947ff26ba4`.

## Live Inbound Replay and Local Custody

At 03:05 UTC on December 11 the active worker was applying coordinator updates to the worktree and preserving displaced files in the replica’s lost-file store. It still reported supervisor `6e385a0d522d` and an outbound head of `1796727294250-000001-g1-m06`. The coordinator head had advanced to `1796958391990-000074-g1-server` by 03:06 UTC. The old supervisor still rejected the newer journal record format. The live tree temporarily mixed source generations, which caused the `repo` door to fail import resolution before it could launch new operations. Existing processes with an exact source capture continued independently.

The ignored archive `coordinator-active-replay-custody-20261211T030722Z.tar.gz` holds the ten scoped displaced versions observed in that log sample and eighteen live comparison files. All 28 entries matched their archived SHA-256 digests and remained stable while read. The archive SHA-256 is `584299ff9f4925c3d515f2bf1bcca40d123da3cb32555366f3ffb50825f17422`. Earlier recovery archives retain the pre-replay workspace and the subsequent local delta.

An overlap in React turn driving requires combining incoming isolated-job fairness with the locally tested document-receipt attribution and cancellation rules. The incoming file and displaced version are both preserved. A structural merge is being prepared privately and will be checked against the live version before landing. Hub workspace reconciliation similarly waits for the incoming members to materialize so the local package alias can be merged against the current manifest.

The newer coordinator bundle `d1707f80230b884919e76dc21b36b7803b3a067903a177ff9ccf10fcf29217fa` was checked against all 2,644 files in its seal. The official staging operation selected this digest and was copying it into a private temporary code directory by 03:07 UTC. No live boot configuration was changed. A disposable version 9 boot installation successfully reconfigured to a sealed module path and back again with the same boot file hashes. The local installed boot and stage files were separately archived and rehashed under `replica-boot-custody-20261211T030103Z.tar.gz`, SHA-256 `ccb8448499c2ba7a09f0f690679607ba47662f1a76298a1f6c5beef9f4435107`.

## Boot Handoff and Verified Conflict Copies

The staged coordinator bundle completed its self-check. A second check against a private mirror of the actual worker state loaded 78 modules, compiled 34 schemas and validated ten text catalogues. All 2,644 files and 29,745,185 bytes of the local cache matched the seal from the coordinator.

Normal replay installed boot version 16 while the running process was still version 9. The older metadata rebind was abandoned before any write. The installed boot files matched their manifest and the boot program matched the current worktree entry. The existing macOS service gracefully replaced boot PID 61854 and worker PID 62410. At 03:15 UTC new boot PID 12805 reported `running` on version 16 with worker PID 12938. Its first fresh health and journal frontier are still being checked.

The wider lost-file inventory independently SHA-256 verified all 392 recorded displaced local files in the sampled replica log. Every file existed and matched its exact recorded loser digest. The copies total 14,939,498 bytes. The local inventory is `replica-inbound-custody-inventory-dec11.json`, SHA-256 `9e5fa6e4fa035cd83f05aeb05c4ed3247855c7e1ae1d318c298f18ea1972cad3`.

## Publication Resumed

The new worker restarted gracefully under the same boot-16 owner and attested code `a00bffd51cb7eed3b7447e7dfe37ef4ee8102c25fb84abcfa12d39847b176442`. Its physical journal head advanced on December 11 from the December 8 frontier. The new journal policy held unsafe inbound writes from older publishers and allowed protected local publication. The inbound backlog and the shared-source trust gate are still being checked. No Git repair or journal cursor override was used.

One absent build-door dependency was materialized from the fully verified coordinator seal. Its live importer matched the sealed importer byte for byte, and creation used an exclusive link that could not replace an existing path. The door proceeded to a separate mixed-generation failure in the unit-cache eviction schema. Direct repository script ingress worked for the current renderer tests using the repository’s Vitest owner policy. See [React Replica Custody Reconciliation](react-replica-custody-reconciliation.md).

## Build Path Reconciliation

Three absent build graph modules were restored individually from the verified coordinator seal. Each live consumer matched the sealed importer byte for byte, and creation used an exclusive link. The restored modules cover captured graph discovery, the workspace analysis store and admission-memo segments. Three missing cache eviction schema declarations were also reconciled against the local recovery archive with all unrelated live declarations preserved. The cache holder suite passed 17 checks with a separate Python oracle.

The normal repository tool command and test routing work through the retained sealed implementation. The current kernel still reports gaps during promotion, and the direct developer startup detects an independent cache partition declaration mismatch. The managed native reinstall dry run resolved 3,632 command imports and progressed to project graph planning. Publication continues with the active worker, while the latest incoming queue sampled at 03:37 UTC remained over 340,000 events.

## Durable Replay Custody and Command Repair

All 392 entries from the independently checked conflict inventory now have their exact content in `replica-all-conflict-custody-20261211T034346Z.tar.gz`, SHA-256 `3ead4f9d856ca8cb8f0a15b7e19f62e4d470799bd8770e15f6bee905bfdc10ee`. A repeated replay had updated the lost-file slot for the root script. Its earlier recorded bytes were recovered independently from the pre-replay archive and the shared content store and matched before inclusion. Every archived member was rehashed.

The missing CLI fallback module was recovered from the coordinator’s exact journal event `1796959489299-000006-g1-server` at the matching content-store hash. Its path was created exclusively. The existing Vitest declaration reader was moved to the module that the current task kernel and its tests import, with the original owner API exported through the same module. Three focused rules passed, covering schema declaration, an independent Python selection check, and exact nearest-owner resolution.

The WGPU and native startup cache declaration was reconciled to the current authored Rust shard upper bound. Independent schema checks accept the actual policy and preserve the closed rules and capacity boundaries. The native launcher recovery dry run reached the project graph and exhausted its retries on the same project membership observation. Its first direct managed recovery took a source snapshot and reached Cargo selection, where mixed compiler-tooling generations were refused. A fresh managed recovery is running after the command repairs.

## Active Frontier and Remaining Peer Inputs

At 04:05 UTC the boot-16 worker was synchronizing with code `69fb001f4b76af19d42f7f92f75c44a9b6165c940a394b3fcb2860f3eb1785eb`. The physical g1-m06 journal was at segment 140 with 2,786 events and 899,000 bytes. Live replay and guarded publication continue. The bounded frontier audit records the sampled origin cursors, protection holds and the exact React reconciliation digest. See [Replica Frontier](replica-frontier-2026-12-11.md).

The React driver now combines the incoming isolated-job fairness change with exact document-effect receipt adoption, transfer ownership and cancellation. The current targeted runtime suite passed 165 tests. The sampled journal does not establish publication of that exact driver digest. The current component driver also includes the subsequent separately tested WGPU renderer-only capture change.

The ordinary repository tool path successfully promoted the current sealed command graph. Native installation has reached the managed native build child and is using its own changed-input retry. The peer Hub workspace still declares 13 absent XLSX member manifests. A bounded source and journal check located the peer root XLSX file. The child closures remain unavailable through the sampled authenticated sources. Their owner can converge them through ordinary publication of the complete crate closures or an authenticated exact source snapshot. The local Kit workspace alias is held in the preserved source pending coherent replay. See [Hub XLSX Ingress Follow-up](hub-xlsx-ingress-followup-2026-12-11.md).

## Coherent Hub Workspace and Kit Alias

The live Hub manifest changed to `6c8dd75bd1e7b51f4f84ecf6311a4771261a3d5b100ff14c2004c101e405db36`. It now declares 340 members and every member manifest exists locally. The earlier 13 unavailable XLSX children are outside this source version’s declared member list. The latest admitted WGPU owner had reported that the separate Sourcing Kit-member workspace dependency was missing.

I preserved the current incoming manifest byte for byte and added the single `semio-s-artifact-stdio-semio-kit-member` entry from the pre-replay archive. The alias resolves to its exact named package. Parsed TOML equality after removal of that entry, plus the guarded immediate pre-write byte comparison, verified that all peer declarations were preserved. The resulting manifest SHA-256 is `046c95e213b0d36bf761d997225a00e0c29d60fc70b283b8c0f1e7bcf255d7be`. The registered Cargo command passed `metadata --locked --offline --no-deps`. Full metadata and managed renderer verdicts remain pending.

At 04:23 UTC the daemon health record showed worker PID 73370 and code `3d3af2a85f0a699a846c50407b55160fcdddbb3fa9d42f2085aadeba44348278`. Recent log batches still show publication. Shared-source trust remains blocked while guarded replay continues, so the active worker and local checks do not establish full fleet convergence. The latest local Hub manifest still matches the single-entry reconciliation. The post-archive check found no additional lost-file records through 04:17 UTC. See [Replica Custody Follow-up](replica-custody-followup-2026-12-11.md).
