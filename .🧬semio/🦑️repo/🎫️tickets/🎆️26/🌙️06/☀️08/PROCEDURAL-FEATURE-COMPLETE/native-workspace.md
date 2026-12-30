# Native workspace dependency

The Procedural Rust test stopped before compilation while fetching dependencies for the DWG edits crate. The DWG edits manifest inherited a dependency on the existing edit-foundation crate, but the DWG workspace did not declare that dependency or list its crate as a member. The original log did not retain the nested Cargo diagnostic, so the exact cause of that failure still needs confirmation. The workspace manifest now lists both. Both DWG and hub lockfiles already contain the foundation crate.

Validation: the live DWG manifest scan found no other missing inherited workspace dependencies after this change. A locked Cargo metadata invocation remained queued by the capacity governor for nearly four minutes and was cancelled without running. The requested Rust test therefore remains unverified. Capacity blocker g1-m02-345 was reported.
