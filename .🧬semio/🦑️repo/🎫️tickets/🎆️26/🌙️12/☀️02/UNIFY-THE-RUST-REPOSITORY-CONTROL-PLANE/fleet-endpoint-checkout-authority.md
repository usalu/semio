# Fleet endpoint checkout authority

An explicit checkout with missing fleet facts incorrectly resolved the scheduler of a different checkout named by the environment. The new two-checkout test reproduced the error. It expected no endpoint and received the other checkout's address.

The resolver now observes the selected checkout once. An explicit endpoint still takes precedence. Without that override, an unreadable or outdated observation ends resolution. The six language-neutral cases cover missing, malformed, expired and empty facts, a direct endpoint override, and a valid selected checkout. A separate command-level test invoked the ordinary status handler and validated its full local-execution report with Ajv. Five tests passed with 27 assertions.

The fix was made after release source `6ac2e8b3` sealed. It is present in the working tree for the following release.

## Concurrent status probes

The status handler previously waited for the gRPC capabilities call to finish before asking the HTTP scheduler for its queue and workers. A real pair of loopback listeners each waited for the other to receive its request. The earlier implementation hit the three-second deadline. The corrected handler starts both probes together, preserves their independent responses, and cancels outstanding requests when the caller cancels or the status operation ends. The paired fixture completed in 13–36 ms in two runs. These are fixture durations. The complete endpoint and command suites passed 13 tests and 488 assertions, including a real worker process and a hermetic action. This change also follows release cut `6ac2e8b3`.

The repository-pinned TypeScript compiler also checked both changed suites and their transitive imports with no diagnostics.
