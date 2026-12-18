# MCP Held Checkout

`withHeldMcpCheckoutV1` borrows an existing managed checkout through its verified snapshot holder. Its opaque handle is bound to the exact original invocation, workspace, mode, source digest and issued control. `requireHeldMcpCheckoutV1` accepts descendant controls of that same invocation, checks current control and caller authority, and refuses forged, expired, foreign or contained-alias invocations. The handle expires after the body settles; callers must retain and join their own accepted work within that scope.

MCP component admission accepts the optional handle as its final argument. It validates it before and after the consumer, checks any separately issued source root agrees, and verifies model source evidence against its held root without opening another snapshot holder. Explicit source-root callers without a handle retain the previous checked snapshot path.

Managed Bun ran three focused files: 33 tests and 450 assertions passed. The checkout test uses a real managed snapshot and actual issued invocation/control, including foreign and expired handles, sibling control, contained alias and cancellation. The model fixture exercises the optional-handle flow with ports. No gateway launcher or native build was changed in this step.
