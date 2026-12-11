# Warden disk isolated runtime proof and handover checks

No Warden daemon was started, restarted, signaled, or edited. The scoped checks use the registered repository light-tool path; the test's Warden loop is a fake-clock isolated instance with injected ports and a temporary directory, not the production daemon.

## Existing controller and independent fixture

Run `20261210T013655888Z-46923-ufsbmc`: four existing tests passed, 87 expectations, including the independent Python authored traces, actual controller and admission replay on every scenario, an injected Warden-loop/controller lifecycle, and real image-facts function with shard ports. Exact command, from repository root:

```sh
repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🧪️tests/🟦️.ts' --test-name-pattern 'every scenario is replayed|Law: the real controller and the real admission wait|MOUNTED:|every shard image'
```

A previous attempt without the `./` prefix was safely rejected by repo before Bun scanned the tree (run `20261210T013649914Z-46707-rgf310`); the command above is the passing one.

## Actual disk facts through the real controller

Ticket input `warden-disk-isolated-check.ts` imports the current real `measureDiskImageFactsV1`, host facts and actual controller, uses in-memory scoped publication and an injected disabled reclaim, calls one observe tick and verifies the state schema. Run `20261210T013734491Z-48878-qnceqg` passed: one real image-facts read, five image rows, one valid published state, zero reclaims. Nine directly relevant source and policy bytes were SHA-256 checked before and after the operation; the run output records exact hashes, including real adapter `ed86d2a240584d36cb7c300645fa0d6372c3cdd246c34bbb76973e7809e39b7d`, controller `a90ec14ebee9dbfac1e94f51656f14b781eb073bf0190eb1d1adbd26f6aed3ba`, budget `38867cd23e6275580f5341e798ec5ce691c6db08e818976f16394da67db7c7cf` and budget policy `2e1313a2533ab305f20416e75106eaecac3abcf5c3e23d148c6986789294e740`. This does not establish a coherent whole-program cut, test the staged source-roster patch in a running Warden, or exercise real reclaim. Exact command:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/warden-disk-isolated-check.ts'
```

## Quiet-window handover verification

After BIM compilers conclude, re-read and reconcile the Warden schema and staged patch, capture the old Warden PID and process birth identity, and apply the reviewed source change only in the coordinated window. Its existing digest mechanism arranges a successor and retires the old instance; observe rather than signal it. Ticket input `warden-post-handover-check.ts` is prepared for this later check and was syntax-checked only (`20261210T013838203Z-51813-ps0a1j`); its behavior is not yet demonstrated against a successor. With the actual old PID substituted:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/warden-post-handover-check.ts' OLD_PID
```

Success requires a different live PID, valid fresh memory and disk states naming that same PID, lock PID plus start identity matching the live process, running code digest matching current sources, enabled disk state with volume and image observations, and a second advancing memory tick and disk timestamp without a newly logged disk watermark failure. The checker waits at most 45 seconds; failure is a diagnostic, not authorization to kill or restart a process. Additionally inspect handover log and birth timing for an enforcement gap: matching successive states alone cannot prove continuous enforcement or successful real reclamation. Retain the prior six-file roster candidate's limitation: it is not a proven complete dynamic dependency closure.
