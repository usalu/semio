# WGPU stalled-overrun constant export

The held 22bef release failed because WGPU uses `semio_framework_job::STALLED_OVERRUN_LIMIT_US`, but the original constant belongs to `semio-framework-trace` and the job context step and explicit context facade omitted it. The live fix reexports the same constant through both owners; it introduces no duplicate value, dependency or lock change.

The held unit graph confirms Wasm dependency chain WGPU render 1280 → job 203 → context 209 → context-step 213; host counterparts use the same source roots. The original trace constant equals `GUEST_LIFECYCLE_TURN_CEILING_US`. The existing real WGPU prepared-present fixture asserts the exported constant against its neutral law, but its Rust test has not run. The focused source test `job-stalled-limit-export-check.py` failed at each missing facade before each edit, then passed (`20261229T182159720Z-13652-nbyuq1`). It checks source wiring, not Rust type checking.

Latest scoped `repo limits` reported no source overage: context-step 234,793/262,144 bytes; job 243,585/262,144. The gate also reported two pre-existing unrelated debug macro findings in context owned and testkit modules. Pinned rustfmt was cancelled awaiting a 512 MB lane with only 117 MB spare; no parser or Cargo compiler ran. The held cut was not modified.
