# Fleet Process matrix readiness

`repo remote-execution status` is the supported read-only scheduler observation and returns `server.workers[].properties`, origin, freshness and headroom. At 11:23:10 UTC its eight registered workers (`g1-m13`, `g1-m10`, `g1-m02`, `g1-m21`, `g1-m06`, `g1-server`, `g1-m04`, `g1-m03`) all lacked `semio-operation=process-matrix` and `semio-process-matrix-until`; m21 had headroom true. Compact observation run `20261220T112310569Z-98441-c87xvx`. This is a point-in-time scheduler advertisement, not proof no worker can become ready. No remote operation was submitted.

The sidecar advertises these properties only after `requireProcessMatrixReadinessV1` validates the worker-local signed receipt, its age (60 seconds), source, browser location and volumes. The operation admission repeats authentication. Relevant owners: `🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/👷️worker/🟦️.ts` refreshProperties, `🚀️offload/🛰️remote-operation/👷️worker/🟦️.ts` readiness check, `🚀️offload/🛰️remote-operation/🧾️process-matrix/🚦️readiness/🏠️local.ts`, and readiness `🔣️.json`. `repo fleet status --section=workers` describes general readiness and cannot substitute for these properties.

Named remote selection checks ordinary `namedSetup`, but the shipped action still requires `semio-operation=process-matrix` as a platform property (`remote-operation/🔌️client/🟦️.ts` lines 131–140 and 195). Scheduler placement therefore requires the advertisement, and the worker independently verifies the fresh signed receipt before starting (`remote-operation/👷️worker/🟦️.ts` lines 84–85). Named execution does not invoke the publisher.

At 14:44 UTC `repo remote-execution status` returned `Execution status observation failed`; no current scheduler properties were observed. The earlier 11:23 result is stale, and no present worker eligibility can be inferred. No remote operation was submitted.

Fallback `repo fleet status --json --section=workers` at 14:45 returned 22 rows but no scheduler `properties` or Process matrix readiness tags. It cannot determine signed eligibility. Raw summarized run `20261220T144511624Z-54999-74ef9u`.

A later flagless scheduler status probe also exited 2 with `Execution status observation failed`; no current operation/expiry tags or eligible workers could be established. No job was submitted.

At 16:20 UTC the scheduler status recovered. Fourteen workers advertised properties, twelve advertised the general run operation, and none advertised the Process matrix operation or expiry. The signed Process matrix gate still has no eligible worker. Observation run 20261220T162057287Z-76731-7c6r2v. No job was submitted.
