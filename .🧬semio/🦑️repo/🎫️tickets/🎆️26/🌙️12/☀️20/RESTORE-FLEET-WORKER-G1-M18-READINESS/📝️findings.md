# Fleet Worker G1 M18 Readiness

- The local replica identifies this machine as `g1-m18`, with synchronization enabled and its daemon running. It reported 815 incoming files queued and 6,637 overwritten files preserved under `.cache/f/lost`; the manifest sweep was not complete. Do not reseed or rejoin without investigating these preserved files and convergence.
- `repo fleet why-not-ready g1-m18` reported native stage 1/6, `repository:command failed with exit code 1`. The cause of the earlier exit 143 remains unverified.
- The installed repo reported that its contract or schema differs from the checkout. Fleet health contained stale Cargo contract diagnostics recommending `repo run repo-mcp:install`; the attempted reinstall waited for memory admission and was cancelled without running.
- `repo fleet hostname apply` waited for memory admission and was cancelled without applying a hostname. The host name was `Uelis-Mini-4.fritz.box`; applying `semio-g1-m18` requires an interactive terminal and sudo.
- Fleet status showed active work and memory admission pressure. Do not kill other agents' work to free capacity. The worker status service and native failure still require investigation and readiness has not been achieved.
