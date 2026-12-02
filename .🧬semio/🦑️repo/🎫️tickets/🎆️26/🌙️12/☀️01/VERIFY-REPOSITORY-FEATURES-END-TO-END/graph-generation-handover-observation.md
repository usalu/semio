# Graph Generation Handover Observation

The scoped `os-hub:io-matrix` run captured source 440cffa5563d, loaded its graph client and requested one task. The graph service reported its predecessor, PID 63090, as busy and kept the plan. The predecessor's descriptor independently reported one busy slice.

At 06:10 CET the predecessor's Bun worker, PID 34571, was stopped and had accumulated 2 minutes 41 seconds of CPU. The operating system no longer listed that worker at the next check. At 06:12 the same predecessor launched a different slice worker, PID 61345, whose CPU time increased. The predecessor remained busy across the change. The machine warden log had no matching suspend or kill record for the inspected worker PID, so the cause of the stop and replacement is unverified.

The service descriptor reports pool occupancy, which includes reserved slots and queued work as well as running children. A gap with no visible worker child can therefore still appear busy. The implementation and generation-handover tests expressly keep a previously started slice in its generation across admission and retries. The live observations confirm a progressing predecessor process tree, with no sealed graph receipt or completed Hub run yet. No shared service, worker, grant, or descriptor was modified during this diagnosis.

The six-case handover suite initially failed three cases because its fake worker inherited the real host warden's hold and never started. The harness now injects its own hold, restart wait, claims and process reaper alongside the existing fake reservation and worker. Fake process identifiers cannot be sent to the real host infrastructure. The rerun passed all six cases and 19 assertions, including the independent SQLite descriptor-selection oracle. This change isolates verification of the handover rules. The live Hub browser run remains pending.

At 06:24 CET the live XLSX matrix advanced past its predecessor and started reading its own graph slice. The inventory log subsequently reported 510 completed owner checks. There was still no task execution, browser result or sealed graph receipt observed.
