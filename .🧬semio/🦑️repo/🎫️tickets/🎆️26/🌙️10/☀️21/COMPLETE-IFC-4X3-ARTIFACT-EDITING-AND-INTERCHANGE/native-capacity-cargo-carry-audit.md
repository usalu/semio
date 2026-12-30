# Capacity run to Cargo broker source audit

Static source inspection only; no capacity or Cargo command was run.

An explicit carry path exists. `host-capacity/⌨️command/🟦️.ts:104–117,142–152` makes an explicit `--memory` request retained, checks a recognized nested Cargo floor, authenticates the retained grant and passes its environment into the child. `host-capacity/🟦️.ts:471–485` keeps a live retained enclosing grant, asks the gate for Cargo orchestration, verifies an inherited handle and its floor/CPU, then carries the handle environment and admitted floor into Cargo. A non-retained enclosing grant is deliberately stripped and gets a separate orchestration request.

The native compiler admission broker `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts:70–94` reads the verified parent ledger reservation as compiler allowance; its unit admission compares predicted compiler and noncompiler use against that allowance. This supports reuse of the retained parent rather than automatically reserving the same amount again. When extra capacity is needed, the growth port explicitly obtains a supplementary reservation; exact retained grants are not grown in place. The outer memory is therefore not a promise that every compiler unit fits, and growth can still queue or fail.

This establishes the source-level capability, not successful admission for a particular command, floor, nested invocation or machine. No claim is made that the currently queued Cargo task inherited such a grant. Confirm with an owned run receipt showing inherited grant identity and broker allowance before treating a specific run as evidence.
