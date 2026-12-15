# Bitmap Native Retained Constructor Audit

The Bitmap editor native mirror reported 55 passed and 7 failed. Both history-edit failures refuse during real replay maintenance: store-replacement quote and archive initializer report retained mutation preparation lacks a bounded constructor.

The framework trait in replication/mutation/retained returns UnsupportedOwner from its default birth_work. retained_mutation_birth_work calls it before construction. Bitmap mutations/retained implements RetainedMutationPreparation and its fixed empty new constructor but omits birth_work, so it inherits that refusal. This is a production-path contract omission, not just a stale acceptance fixture. Supply a truthful bounded construction work quote and rerun both history acceptance tests plus bounded admission tests. No birth_work implementation was found anywhere in WFC plugin sources; other mutation preparation implementations require the same audit.

The five brush receiving failures are separately owned by the browser agent; they must not be attributed to this constructor without their own trace.
