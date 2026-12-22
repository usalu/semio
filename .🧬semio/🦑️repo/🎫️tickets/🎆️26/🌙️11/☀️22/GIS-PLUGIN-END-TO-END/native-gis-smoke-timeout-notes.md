# Native GIS smoke deadlines

Ordinary MCP requests retain a 75-second deadline. Disposable artifact creation and opening and inference execution receive ten minutes for managed cold capacity. On any deadline the client sends `notifications/cancelled` with the original JSON-RPC `requestId` before rejecting. The transport and job cancellation contract is documented in `🌉️mcp/📣️notify/README.md` and exercised by its quick tests. This is a cancellation request, not proof that the server has stopped the operation. Acceptance assertions and workspace scope remain unchanged.

At 20:25 CET the pending disposable probe gained a progress token and the same bounded deadline for semantic `artifact_validate` as for cold create/open and inference. The interpreted codec alone has a 150-second policy window and validation can also activate the guest, so the former 75-second client window could conceal a valid gateway result. The deadline regression failed as expected in `20261213T192507932Z-54885-fq0s3h` and passed all three tests in `20261213T192514141Z-55090-e3jxzw`. Probe-only change, with JSON-RPC cancellation retained. The receipt observer starts the updated probe after current publication.

## Cold initialization during repository startup retries

Two explicit cold smoke invocations exhausted the 75-second `initialize` request while the repository startup continued retrying live module loading. The bounded explicit `--wait-fresh` initialization allowance is now 180 seconds. Ordinary initialization and other control requests keep their 75-second deadlines. Expensive GIS tool calls retain the existing progress token and ten-minute deadline. The smoke also forwards bounded module link and implementation-promotion diagnostics from the owned child so the exact startup error is visible.

The new deadline fixture reproduced 75 seconds in `20261220T153809509Z-79855-x8iti8`. The four Node tests completed in `20261220T153823040Z-80217-okaajg`. Six independent SQLite deadline observations matched in `20261220T153823030Z-80218-rh14li`.
