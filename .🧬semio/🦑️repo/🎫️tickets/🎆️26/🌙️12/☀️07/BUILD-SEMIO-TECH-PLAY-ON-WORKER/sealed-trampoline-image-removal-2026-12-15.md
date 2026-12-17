# Sealed Trampoline Image Removal

The live trampoline still statically imported the deleted fixed-images opener and invoked it at startup. Removed that import and invocation, consistent with the directory-partition backend and prior image-stack removal. The edit only changes `🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts`; no snapshot or active build was touched.

A read-only static check resolved all 16 literal relative module targets of the trampoline. The separate string `../../⌨️command/` is a dynamically concatenated URL prefix, not a literal import. The existing focused `🚦️trampoline/🧪️tests/custody.test.ts` imports the actual module and checks inherited pin admission against JSON vectors and a SQLite oracle; it makes no image-attachment assertion. It has not been run while the active graph build is using capacity.
