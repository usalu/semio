# Metadata Retry Resident Work

In the retry driver, admitting a payout reserves native Work before its construction grant settles. The previous selector returned to a separately funded local Admission-to-Effect stage after that grant, even though the native Work action was still resident. Opening the nested local Work reservation explains the original issuer/resolved quote invariant seen in the four central cancellation cases.

The retry driver now derives the native admission, effect and Work phases from the same resident payout and proof. It retains the existing paid Admission stage until the native Work settles, then performs one paid local transition to the Post stage. The original effect operation and reply recovery remain owned by their existing native controller.

The full shaped metadata suite and `audit-xlsx-retry-resident-work.py` pass, including repeated grant, Post and retirement refusal cases; the latter asserts it observes resident Work and always routes it to native control. The failed central native seal predates this change; no new native run was launched.
