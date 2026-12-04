# Viewer native build-script wait

The V10 retained Viewer archive run uses its own managed Cargo test lane. The test binary has yet to run. At the observed point Cargo was waiting on the `serde_core` build-script cache shim, PID 17158. The shim had no child and no open network socket in that sample. The local slot was held by a live, separate Cargo lane compiling a build-script binary, which rules out same-parent slot recursion for that lock sample.

The lane event log subsequently recorded `slot-wait` at 220 ms, the `script-miss` result after 184.038 seconds, and a successful `script-publish` 12 ms later. Cargo continued to the next `serde_core` compiler unit. The ordinary host-capacity waiter list was empty during the earlier sample because it tracks a different admission layer. The script-miss timer covers the offload attempt, local slot acquisition, and execution. An early slot-wait event and a single aggregate duration cannot attribute the full 184 seconds to one of those stages.

The useful measurement is separate elapsed time for remote offload, local slot acquisition, and local script execution in the unit event record, exposed with the owning lane and operation in status. Add that measurement before changing slot or fleet policy. The observed unit completed under the current policy and the acceptance owner remains live.

### Correlation with the offload log

The offload event records sharpen the diagnosis. The 184-second `serde_core` build-script miss had an immediate offload decline because the script spawns a process. That delay belongs to the local path. Two subsequent compiler units followed a different path.

| Compiler unit | Remote attempt elapsed | Remote response | Local result |
| --- | ---: | --- | --- |
| `semio_framework_value_shared_issuance` | 168.977 s | HTTP 503 Busy on CAS | The same wrapper published a local miss result. |
| `itoa` | 256.093 s | HTTP 507 Insufficient Storage on CAS | The same wrapper published a local miss result 26.165 s after the offload fallback. |

The storage errors come from the remote content service, whereas the worker's local workspace disk and scheduler budget are separate resources. Both affected compiler units completed after fallback. The slow remote stage is a reproducible measurement from the active native Viewer archive lane; the eventual archive tests remain pending.

Across the live Cargo invocation from 16:43:15 through 17:49:44 CET, the lane recorded ten 503 fallbacks and four 507 fallbacks. Their recorded offload intervals did not overlap and occupied 38 minutes 5.295 seconds in total. The measured intervals establish how much time this lane spent in optional offload attempts that ended with those responses. They do not measure an alternative run or establish how much time an individual retry or request consumed.
