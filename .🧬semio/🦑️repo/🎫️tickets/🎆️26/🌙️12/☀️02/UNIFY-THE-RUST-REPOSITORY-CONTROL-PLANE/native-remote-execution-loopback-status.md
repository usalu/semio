# Native Loopback Scheduler Status

## Route

The public `remote-execution status` already projects the result in Rust. An explicitly configured scheduler still caused it to launch Bun, even when there was no configured Remote Execution API endpoint and the only operation was one HTTP GET. The native path now uses the bounded numeric loopback socket from the operator cancellation route for this case.

The local eligibility checks require the live implementation, matching authored policy and wire schemas, a literal HTTP loopback address, and no separate gRPC endpoint, fleet facts, proxy or alternate cache-token configuration. The existing transport continues to own all other cases. The native GET uses the existing worker, write, read and default bearer precedence. Cancellation continues to use its original worker, write and default precedence and heartbeat-derived deadline.

Status retains the closed SchedulerStatus projection, public receipt shape and five-second timeout. It reports an unavailable or invalid scheduler as a null server observation and preserves independent SIGINT handling. The loopback client has bounded header/body reads, uses the socket that was checked by the route, and sends at most one HTTP request per invocation.

## Verification

The shared JSON vectors declare the exact GET operand and all supported bearer choices, plus proxy, alternate token, non-loopback, configured gRPC and fleet-facts refusal. The actual scheduler acceptance creates authenticated queued work through its existing gRPC handler, then compares the retained and native public JSON over that same state. It additionally checks wrong credentials, invalid response, German wait progress and SIGINT after the only GET.

`native-remote-execution-loopback-status-materials.txt` lists the nine exact authored inputs. The before-link hashes and the independent installed measurements are retained in the ticket's generated route receipts. `verify-public-execution-loopback-status.ts` takes the checkout, a short private scratch path, the predecessor executable and optionally the native executable.

## Results

The status crate passed all six Rust tests under a normal capacity grant. The focused physical release-source audit found 10 files, 179,313 bytes and 656 active lines on macOS ARM64, Linux ARM64 and Windows x64, with no missing generated sources or boundary excess.

Frozen macOS CLI SHA-256 `df8a4c15012a0ba28c9404e3469bbafa0ff535e3f8270e8b11cdfb9c28737522` ran the ordinary public command with a real queued action and read-token authentication. The direct English and German JSON were byte-identical to the ordinary retained CLI and matched the independent retained transport observation. The wrapped command took the native route. Prototype mode selected the retained route and returned the same observation. Wrong credentials and malformed responses produced null server observations.

| Invocation | Retained | Native |
| --- | ---: | ---: |
| EN | 137.72 ms | 23.06 ms |
| DE | 54.47 ms | 13.08 ms |

These are single paired process samples on the same queued scheduler. German progress appeared before interruption during a blocked GET, and the native process exited 130 in 56.41 ms with exactly one request and empty stdout. The shared transport also passed the real retained/native cancellation matrix on this binary, including authentication refusal and stalled request SIGINT after one POST in 52.80 ms.

The 768 MiB combined fixture request was withdrawn before admission and exited 130. The sequential test used ordinary `repo tools exec --light` with the frozen native CLI and the project-pinned Bun for the scheduler and retained reference. The nine product input hashes matched before and after the checks. Linux and Windows results are physical release-source audits.
