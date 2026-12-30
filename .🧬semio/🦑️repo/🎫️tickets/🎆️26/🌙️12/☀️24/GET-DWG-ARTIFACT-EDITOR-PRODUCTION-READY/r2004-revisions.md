# 🕘 AC1018 revision-history profile

Added a version-qualified R2004 revision-history encoder that writes the documented three zero RL values only when the semantic history is empty. Nonzero format fields or entries are refused rather than silently discarded. The full-file writer guard remains in force. Local ODA section 18.1 describes this profile and states that subsequent bytes may be unknown, so no broader preservation is claimed.

A neutral 12-byte fixture is independently checked with DataView. The Rust regression compares exact bytes, reads the section back with the existing decoder and tests rejection of each nonempty semantic field. Focused repo test-rust request g56:5 is pending; no native result is claimed.

A version-qualified section inventory is not yet safe: the R2004 auxiliary wire profile has no matching version-aware semantic/storage representation, and R18 AppInfo has a different string-based layout from the current R21-style model. AppInfo is optional according to the specification. Header variables, entity/object bodies, exact per-version section selection and full-file independent validation remain outstanding.
