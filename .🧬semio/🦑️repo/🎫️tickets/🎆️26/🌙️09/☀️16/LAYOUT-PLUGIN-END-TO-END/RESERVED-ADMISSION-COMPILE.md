# Reserved Admission Compile Fix

The instance app exported a measured reserved-admission function that did not exist under that name. Its existing host-like implementation already returned the settled invocation and measured job-step count, but was test-feature gated under a different name. It now owns the requested public name without that gate; its two existing test references use the same name. The existing job driving, turn renewal, and commit path are unchanged.

The captured build log contains one actual error diagnostic for this crate. The central build owns the rerun.
