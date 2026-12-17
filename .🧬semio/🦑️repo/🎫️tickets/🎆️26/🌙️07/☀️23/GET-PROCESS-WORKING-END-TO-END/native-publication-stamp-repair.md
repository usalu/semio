# Native publication stamp repair

The active cache partition opener declares `native.publication` from the native storage schema at module load. The closed format-stamp table had lost both that entry and its `native-fixed-image:` resource binding, causing the source door to fail before it could run. The marker that the retained d48 entry points to was also missing. The live publication owner still checks physical ancestor identities, so the exact retained `ancestry-bound-v1` marker was restored, followed by its exact table entry and resource binding. Unrelated later schema changes were preserved.

The actual opener imports successfully after the repair. `native-publication-stamp.test.ts` validates language-neutral vectors with Ajv and compares the real registry's matching and changed-marker exclusive-lease decisions with SQLite. The test passes 13 assertions. The test uses an injected reader; it neither opens an image nor starts a service.

Final verified SHA-256: native storage schema `4dbde4a647229ec7af92a5d63ce8e8b59465cc6a00fca6cb7dd245d6ddc04fa6`; format-stamp schema `4c2a9962c01947d13c8540d2b32bfda026e0a9842adfe0a892bd1824cfb23e4e`. No promotion, compilation, daemon signal, or git mutation was performed.
