# Flow playground source selection

The root launcher now parses the retained snapshot that the boot-component stage consumes. The schema limits that selection and repository compiler placement to the Flow React prototype request and rejects conflicting source choices. The existing issued launch and compiler-store checks still control access to both resources.

The type of the boot-stage result now includes its optional source root. The result schema requires boot component facts and accepts a source root only on that stage. The portable request and result fixtures reproduced both gaps before the fixes. SQLite and Ajv independently checked the expected request decisions, and Ajv checked the child result cases. Twelve focused tests passed with 148 assertions. The repository TypeScript compiler found no errors in the four roots. This run verified the launcher and stage contracts. It did not build all Flow components from a real managed checkout snapshot.
