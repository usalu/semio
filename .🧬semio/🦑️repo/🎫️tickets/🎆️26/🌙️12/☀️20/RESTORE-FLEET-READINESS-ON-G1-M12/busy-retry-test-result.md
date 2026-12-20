# Updated Busy Retry Test Result

`repo test-file` for the sealed trampoline suite ended with exit 1. Its source snapshot could not be sealed because the checkout-snapshot volume policy was missing, so the runner explicitly fell back to the live tree. The two new tests passed: repeated busy responses released the capacity scope before each retry and stopped on a non-busy refusal; cancellation during the retry wait exited 130 after one promotion attempt.

The full log also contained four failing tests: the light-command snapshot behavior, explicit promotion settle behavior, background cache collection, and nested partition-pin admission. The compact final summary listed only the nested partition-pin failure, while the first-failure metadata named the light-command test. These failures and the live-tree run prevent claiming the suite green or the repair verified under a consistent snapshot. The pre-change pinned run had failed the new busy-retry test.

The volume policy was still missing locally at the latest check, and read-only peer checks on g1-m02, g1-m03, g1-m14, and g1-server all reported it missing. The exclusive-create process was cancelled while waiting for capacity and made no write.
