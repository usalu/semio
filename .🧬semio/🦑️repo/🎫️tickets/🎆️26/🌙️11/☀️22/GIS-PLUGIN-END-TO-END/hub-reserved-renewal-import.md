# Hub Reserved Renewal Import

The failed retained cut 355331472ef7 imported a nonexistent renewing reactor driver. During this check concurrent live edits replaced the former three-argument driver with a four-argument driver returning output and step count; the instance import and both call sites now match it. Its step loop calls the supplied fallible renewal before each step_job. The two other discovered test callers were also updated to provide their host-turn renewal. A bounded source contract check passed; no production files were changed in this audit and no Rust compiler ran.

The repo command failed before dispatch with schema.definitions.LockOwner.pattern undefined (efef16c3), so this narrow read/check used the explicitly authorized native fallback. A final repo probe reported the same error. A new retained cut and real managed compilation are still required to prove the complete build.
