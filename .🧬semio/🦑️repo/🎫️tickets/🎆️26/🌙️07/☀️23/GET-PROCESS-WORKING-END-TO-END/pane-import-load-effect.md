# Pane Import Load Effect

The retained Process3D workspace run failed the mounted cube-import law because its assertion looked only for `Effect::LoadDocument`. The typed-operation publication owner converts that effect to `Effect::LoadOperationDocument` with the original receiver and operation identity before the fixture drains it. Existing framework pane and archive fixture laws explicitly accept both actual effect variants.

The pane law now extracts the pack from either variant, verifies the typed variant belongs to the mounted local receiver and carries numeric operation and generation identities, and retains the binary reopen and exact volume assertions. Failure-only diagnostics also report the input name and length, direct importer failure, invocation diagnostics and output. This distinguishes a genuine STEP/STL importer refusal if one remains; the observed panic alone did not identify which input failed.

An isolated tiny Rust test compiled the exact extracted match arms and exercised both shapes without touching the shared Cargo target. The real mounted test has not yet been rerun and remains necessary after the current native work releases the shared target.
