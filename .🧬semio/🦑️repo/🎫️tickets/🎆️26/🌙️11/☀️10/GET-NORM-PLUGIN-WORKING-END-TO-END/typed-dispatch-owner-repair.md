# Typed dispatch owner repair

Command routes now import viewer_rejects_action and ArtifactToolRawInput through the existing declaration app reexports; no direct dependencies or lock changes are needed. Both typed dispatch calls use the five-argument owner signature. Because the owner has no witness custody, the callable typed route explicitly refuses a true witness request with the same commit-witness-unavailable fault already enforced by the instance and member ingress. This preserves the existing non-witness dispatch without claiming a witnessed commit.

The schema-first two-case decision fixture passed the independent SQLite check in run 20261217T103724780Z-80057-7qfhow. It does not execute Rust; the recaptured native and WASI builds remain necessary.
