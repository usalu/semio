# Nx Funded Retirement Authorizer

The single-file authorizer bundle relocated `import.meta.url` to the staging directory while the native cleanup loader constructed five lazy sibling URLs. The resulting staged runtime attempted to import a nonexistent `🪦️funded-retirement/🟦️.ts` beside the bundle.

The native cleanup loader now uses five literal relative dynamic imports. The authorizer closure scanner can identify each captured module, and the bundle compiler can include each while preserving lazy initialization. The same owner export checks, schema validation, storage custody and retirement logic remain in place.

A neutral JSON fixture lists the five import paths. The focused Bun test independently inspects the actual TypeScript AST, compares it with the authorizer scanner, compiles those exact import forms for both Node and runtime targets through the runtime bundle interface, and verifies that module initialization occurs only on the lazy load. Result: 3 tests passed, 31 assertions, including the actual five source modules and all required owner/protocol exports. Direct import of the actual native cleanup module also succeeded. The real draw graph and WGPU supervisor were not restarted; their current retry owns the end-to-end verification.

The existing native funded-retirement contract test additionally passed 9 cases and 74 assertions, including foreign allocation/roster refusal, changed evidence, open staged receipts and fixed-parent handling. The real owned draw graph subsequently exited successfully according to the coordinator.
