# Find split-package compiler repair

Native run 20261229T190309918Z-20666-0hqemf on 2c77c9700fb0 reported two Find compiler errors. The live split Find package already declares semio-s-artifact-stdio-xlsx-worksheet-pin, and that crate publicly exports windows. job.rs now addresses its WINDOW_KIND_ID through that dependency rather than a nonexistent local crate module. In discovery.rs the retained-source close callback explicitly types its result as Result<RetainedCloneStep, ValueError>, resolving the generic error inference while retaining the existing original-source close and effect semantics.

Readback SHA-256: job.rs 59ce12793d730ab9019eb9d1723ccd7dd5de53cb1beaa75848d10f552a160338; discovery.rs 3d0a751fb8aa78a7b3bdfa49d8721b7f1ee4a63c60cf783efff32f19ca5e7525.

Focused pinned-rustc run 20261229T194246440Z-69000-cp2o7j compiled the actual extracted close-effect expression against a small type/owner harness and passed two laws: refusal or effect error preserves the bytes and binding, while admitted completion releases both. It additionally checked the actual Find manifest, pin module export and corrected consumer path. This is not a full package compile; no Cargo or heavy build ran.
