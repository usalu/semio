# Volume Policy Context

The local Git index contains a historical volume policy with `directory: .lv` and `image: .lv.asif`; the live disk-watermark imports that policy and uses both fields. A read-only directory listing on g1-server showed only `🔎️backing` and `🧪️tests` below the volume directory at the observation time, while the local Git index also listed the absent policy, implementation, and schema paths. The index is not proof of the current fleet's intended source.

`repo claim who` reported no active claim on the policy or resilience support file. No change was made to either path. The updated test remains active and reports that its source cut lacks the policy; its wait is not a terminal test result.
