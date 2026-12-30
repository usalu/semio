# Immediate WGPU and clipboard signature recheck

Read-only recheck found no occurrence of retired `SUSTAINED_OVERRUN_QUARANTINE_STEPS` in the WGPU draw source tree. Its replacement `STALLED_OVERRUN_LIMIT_US` is re-exported by the job context facade and job crate root. Existing `wfc-renderer-stale-abi-release.md` records five clipboard implementations matching the fallible trait; this check found no contrary concrete evidence. The fresh sealed native compile is still required. No build, browser or source edit was made.
