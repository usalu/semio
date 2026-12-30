# 🧪 Lock group consumer tests

Added a focused test in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🧪️tests/🟦️.ts` for an atomic two-slice receipted lock group. It verifies full apply and refusal without partial live apply for missing, duplicate, mixed digest, overlapping paths, stale source base, tampered private metadata, matching-but-invalid source receipt, and source drift during admission. Existing single unmarked closure test remains.

Before the consumer change, focused run `20261229T172442341Z-50932-m4ojvs` failed the complete group with closure refusal. After consumer change, run `20261229T172558763Z-54220-pff59z` passed the focused test with 36 assertions. This is a focused fixture regression, not a full suite or actual landing. No production implementation or schema was edited by this task.
