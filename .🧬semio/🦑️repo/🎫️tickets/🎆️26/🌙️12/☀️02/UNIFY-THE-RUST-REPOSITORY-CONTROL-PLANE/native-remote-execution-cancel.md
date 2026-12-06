# Native Remote Execution Cancellation

## Selected Route

The public scheduler already implements local ticket cancellation through a locked Rust writer. Dashboard task logs and termination use the native daemon. The remaining cancellation that always crossed the TypeScript script boundary was `repo remote-execution cancel <operation|all-stuck>`. The new Rust branch handles an explicitly configured HTTP scheduler with a literal numeric loopback address and no fleet facts or alternate cache-authentication configuration. Signed fleet, TLS, proxies, derived endpoints, and other transport shapes stay with their existing owner.

The route uses the published operation grammar, output catalogue and response schema. It validates the exact authored command policy, resolves the same worker/write bearer selection, registers the standard run, and emits one request to the existing scheduler operator endpoint. The scheduler continues to own the cancellation and enforce operator authorization. Its JSON response is bounded and validated before the command publishes a receipt. A caller signal interrupts the wait and prevents a partial receipt. After attempting a POST, the command does not retry through a second transport.

## Qualification

The language-neutral fixtures cover the accepted target grammar, malformed operands/options, numeric IPv4/IPv6 loopback bindings and other endpoint shapes. The retained TypeScript and independent Node URL cases passed 2 tests and 20 assertions. An independent Ajv validator classified all six target vectors. A physical Bun listener confirmed the scheduler's fixed-length JSON framing.

The locked Rust execution-status suite passed all five tests. The retained command and the public native acceptance fixture use the real remote-execution scheduler and submit actions via its gRPC handler without a worker. The fixture checks bilingual output, actual cancellation observed by the submitting client, an empty result, expiry scoping for `all-stuck`, authorization refusal, malformed response handling and SIGINT after the only HTTP request was received. The frozen macOS candidate `6e3d0c8e16255c64f6cb97bd7c3953c4702b7c2c4fc56d471bc8f0b8a192737a` passed the matrix under a normal 768 MiB grant. English used an explicit join URL and German used the configured scheduler endpoint. Successful runs emitted `remote-execution.cancel.native` without entering the script runtime. SIGINT exited 130 in 53.62 ms after one POST with no cancellation receipt and a finished run record. `all-stuck` ended only the old operation and the freshly submitted one remained queued. The separate request with an invalid operand never opened a connection.

The first public probe used a machine-state directory longer than the authored 120 UTF-16 limit. The binary then saw the actual enrolled state and handed the command to the retained script. That fallback successfully cancelled the fixture operation, with 7.75 seconds measured in the public profile under cold source admission. The corrected probe used a short private mount directory and exercised native custody without changing the product policy. This is a fallback observation, not a paired latency estimate.

A selected source-envelope audit resolved the leaf in the recorded macOS ARM64, Linux ARM64 and Windows x64 compiler configurations at nine files, 176,178 bytes and 593 active lines on each. All were below the authored bounds. Executed platform evidence is macOS.

## Inputs

- `native-remote-execution-cancel-materials.txt` lists the eight authored files. Source hashes before the shared link are in `🗑️generated/routes/native-remote-execution-cancel-before.json`.
- `verify-public-execution-cancel.ts` takes the checkout root and private short scratch, with an optional third argument selecting the exact native launcher. Its temporary scheduler and machine state are retired on exit. The ordinary gate proof and final source witness are in `🗑️generated/routes/native-remote-execution-cancel-public.json`.
- Locked Rust test output is `🗑️generated/native-execution-cancel-final.log`. Selected compiler source closures are in `🗑️generated/xe-cancel-audit`.
