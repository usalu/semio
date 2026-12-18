# MCP Model Receiver Issuer

Added the schema-first closed receiver envelope and parseMcpModelReceiverFrameV1, bounded to 4096 UTF-8 bytes and delegating the embedded request to the existing closed request parser and target check. The portable receiver cases agree with Ajv; the contract suite passed 2 tests and 23 assertions.

## Receiver implementation

The private held-runtime selector now receives one bounded JSON argv frame and retains the existing nonce/PID digest channel. It verifies the issued dev MCP parent selection and mode, bound entry and cwd, receipt origin, runtime/source digest, physical clone and managed checkout. It rederives the publisher from the cut-local relative catalog and compares all request fields before and after refining the child Original. The child retains the parent’s policy, deadline, native resources, tool, selection and launches; only verified codeRoot and sourceRoot are refined. The model facet runs directly under issued compiler and network controls. The clone is rechecked after completion.

Contract and selection suites pass 5 tests and 38 assertions; they cover schema/byte bounds, an invented parent, a digest mismatch and publisher selection. The joint model launch and actual compiler remain unverified. A repo typecheck attempt exited 2 before checking because its own source snapshot rejected the root script path as outside its checkout; no native build was started.
