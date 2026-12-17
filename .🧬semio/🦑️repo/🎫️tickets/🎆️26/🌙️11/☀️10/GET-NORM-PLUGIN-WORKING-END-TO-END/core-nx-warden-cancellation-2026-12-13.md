# Core Nx warden cancellation

Core run 20261213T015403632Z-36027-uesnyo reached Nx, then framework-rs:generate:prototype exited 143 and Nx exited 1. Its daemon shutdown handler logged missing caching.daemon.service-required after SIGTERM; that is a shutdown-lifetime symptom, not evidence of the original initiator.

Local warden cancellation receipts establish the initiator and exact process ancestry. PID 34081 was nx run workspace:components --output-style=stream --parallel=1 -- iterate norm-eurocode --snapshot-sources, with ancestors 31821, 36062, 36028, 36027. PID 37908 was its Nx run-executor.js child, with ancestors 34081, 31821, 36062, 36028, 36027. Under critical compression and swap-out of 440.85 MB/s, the warden recorded cancelling PID 34081 at 4880 MB and PID 37908 at 1782 MB; each was attributed to a 768 MB grant. The Core log then reports owned execution cancelling child 39328 via PID 39325.

The original parent remained live and after OwnedCommandFailure started a new graph plan at identity 440cffa5563d. The log does not identify a fallback backend or reason. No new run was submitted.

The terminal receipt subsequently marked the run failed with exit 1. Its second graph plan answered and verified but did not retry the failed execution. The receipt attributes the failure to alarm 34081.03f089ac and states 922 of 187952 observed files changed while the run executed. No component snapshot was reached.
