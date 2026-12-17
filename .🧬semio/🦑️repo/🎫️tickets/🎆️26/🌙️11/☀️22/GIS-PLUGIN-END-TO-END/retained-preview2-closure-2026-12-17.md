# Retained Preview2 Dependency Closure

Cut `8102ad2a923c05f02a68e57d7ef405f568bd77a3da557140e642574eef7f9ee1` adds `node:util` and the repository formats module to the patch imports. The formats module and WASI module each have no imports. The earlier guard correctly refused this unproved closure.

The fixed policy authenticates the formats module against snapshot rows, requires exactly the five patch imports and zero WASI/formats imports, and refuses dynamic imports. The scratch producer materializes the three authenticated modules at their exact fixed relative locations. The closed artifact receipt binds the formats digest and all source rechecks include it. Error messages identify the offending module.

The exact retained snapshot preflight passed through a lightweight issued invocation. Producer run `20261216T231133904Z-84052-nblbc8` passed five tests and 34 assertions, including a TypeScript AST import oracle, unexpected and dynamic import refusal, archive patching, and source, output and archive tamper checks. No full Hub was started; the owner must verify the live route.
