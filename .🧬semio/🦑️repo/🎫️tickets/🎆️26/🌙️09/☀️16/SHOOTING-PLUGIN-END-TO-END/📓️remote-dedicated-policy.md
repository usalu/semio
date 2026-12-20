# Remote dedicated transport policy

Run `20261220T134955791Z-98252-k4ntua` failed before worker selection because the imported policy unconditionally calls `dedicatedCommandTokens.includes`, while both its exact pinned source and the live schema had no such field, no property definition and no required entry. The identical pre-repair schema SHA-256 was `53f57fd07917a70853d2fb15dd03e0fef0daef09f1b0d67803499bfd73295e5d`.

Typed fleet reads from g1-m02, g1-m04 and g1-m10 all declare the exact same dedicated token `test-rust` and the same required, nonempty, unique token-array schema. Their other schema revisions differ, so only those three clauses were restored in the live schema. A structural comparison against the exact captured pin confirmed no other policy change. The existing dedicated-policy test passed three cases and 13 assertions, including the independent Python oracle and denial of this token in generic transport. No fleet retry was run.
