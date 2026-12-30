# Architect retained command refusal

Ninth release receipt `20261228T135044859Z-83429-4azl2d` found that `build_tool_job` returned a `Fault` where `OriginalTurnFailure` is required. The mismatch/capacity branch is before the funded retained producer is admitted; it now converts the fresh unchanged fault using the established `From<Fault> for OriginalTurnFailure` implementation, which preserves the primary fault and its retained progress. The independently owned viewport type issue was left untouched.

A focused source check verified the exact corrected branch and actual conversion implementation. No compiler was launched.
