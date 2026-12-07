# Named Fleet Scheduler Preparation Reporting

The captured named run against g1-m15 printed a worker decline after the scheduler failed to read the action from CAS with HTTP 503. It reported execution infrastructure but attributed the failure to the requested worker. The audit traced the failure to preparation in CACHE_CHECK, before any worker was assigned. [Captured failure and service trace](fleet-46e64-content-preparation-audit.md)

The scheduler now marks an exception in that preparation phase with google.rpc.ErrorInfo carrying the authored SCHEDULER_PREPARATION reason and service domain. ExecuteResponse retains the existing UNAVAILABLE status. The offload client recognizes the phase only from the typed detail, and the named command carries it through to the terminal fault and machine result. An untagged execution infrastructure failure has its own progress message and fault code. Worker-authored faults still use the worker name and existing refusal categories. Queueing, retries, worker selection, and CAS operations follow their existing paths.

| Presentation | English | German |
| --- | --- | --- |
| Preparation progress | Scheduler action preparation failed. | Die Aktionsvorbereitung im Scheduler ist fehlgeschlagen. |
| Preparation verdict | The scheduler could not prepare the action. | Der Scheduler konnte die Aktion nicht vorbereiten. |
| Other infrastructure progress | Fleet execution infrastructure failed. | Die Flottenausführung ist wegen eines Infrastrukturfehlers fehlgeschlagen. |

## Local verification

The neutral scheduler-preparation fixture drives the public named command handler with its actual local scheduler, gRPC stream, protobuf status marshaling, offload client, and HTTP CAS client. The fixture supplies the staged action digest and returns HTTP 503 at the CAS transport seam. In both languages the action moves directly from CACHE_CHECK to COMPLETED, returns gRPC code 14 and command exit code 2, and prints the CAS cause. The machine result carries the bilingual scheduler-preparation fault without a worker field and passes Ajv against the authored fault schema. Progress stays on stderr, and the final text or machine verdict stays on stdout. The scheduler records a failed action while cumulative submitted, assigned, refused, and offload-rejected counters remain zero. A foreign ErrorInfo and a worker-policy status cannot establish scheduler preparation.

The neutral worker-refusal fixture independently checks bilingual progress with SQLite. The named no-headroom and safe scheduler capacity diagnostics still appear, and the untagged infrastructure row uses the localized infrastructure message without printing its private transport detail as progress.

The gated Bun suite passed 36 tests with 386 assertions across nine files, including public command routing, recovery, cancellation, and lease custody. The run receipt is 20261206T034125873Z-24163-pb66ig. A second focused run passed eight established execution tests with 65 assertions, covering worker-authored fault delivery, missing-blob repair, stream reattachment, and cancellation. Its receipt is 20261206T032921516Z-65443-jo7eu7.

## Dashboard

The Fleet launcher starts the public named command and the generic task session displays its stdout and stderr. The requested worker shown in the task row comes from the launch arguments. The ordinary task log receives the revised scheduler text from the command. The Fleet aggregate reads scheduler and compile-offload counters, with the local witness confirming that prequeue preparation leaves refusal counters at zero.

No dashboard was launched. No fleet process or remote service was restarted or changed. The new phase was qualified with the local scheduler and public command handler.
