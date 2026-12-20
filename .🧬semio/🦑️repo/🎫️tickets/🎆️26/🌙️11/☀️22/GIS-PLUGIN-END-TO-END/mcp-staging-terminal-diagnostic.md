# MCP Staging Terminal Diagnostic

Normal dev MCP stdio staging calls buildMcpArtifactV1, buildAdmittedCargoArtifactsV1, the repository Cargo provider and buildRepositoryCargoArtifacts; its artifact plan owns the Cargo child in framework native-build, not component-pass. Its bounded stderr file is <buildDirectory>/semio-cargo-logs/<capture basename>.log. Previously child close populated only in-memory failureReason, leaving that durable log without a terminal result.

The owner now appends a JSON cargoExit record containing observed code and signal after stderr drains, including on error cleanup, bypassing the ordinary byte cap while preserving status and cancellation handling. Failed log writes cannot be made durable, successful unsuppressed logs are still removed, and an owner that dies before observing child close cannot report an outcome. This change cannot determine the historical PID 27837 outcome.

Neutral fixture diagnostics-terminal.json covers nonzero, signal and success. Focused diagnostics test passed six tests and 57 assertions in run 20261220T050722654Z-23124-fj022e. Ajv validated the actual three resulting records in run 20261220T050740041Z-24050-ffpsa1 using mcp-terminal-oracle.ts. No Cargo build was started.
