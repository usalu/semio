# Remaining Flow descriptor batches

After Note finishes and its actual release receipt is verified, the supported browser-describe wrapper selects release/browser automatically. The smallest selection it accepts is one plugin ID; sequential ordinary commands avoid requesting Note again:

```text
repo dev browser-describe flow
repo dev browser-describe flow-extension-bim
repo dev browser-describe flow-extension-brep
repo dev browser-describe flow-extension-dictionary
repo dev browser-describe flow-extension-draw
repo dev browser-describe flow-extension-list
repo dev browser-describe flow-extension-logic
repo dev browser-describe flow-extension-math
repo dev browser-describe flow-extension-primitive
repo dev browser-describe flow-extension-text
```

This order is a deterministic operator sequence, not a proven optimal or dependency-enforced order. Singleton selection is the smallest supported input set, not a guarantee of minimal memory or successful admission: actual transitive Cargo plans, current disk floor, host memory, receipts and locks still govern each invocation. The driver uses warm generation; the pool can reuse a compatible same-workspace and crate lane or retag an available same-owner kin or LRU lane, with Cargo fingerprints determining valid units. A stable product lane instead has a full product-key receipt and exclusive claim; it is not automatically retagged as a different product. No guarantee that a specific batch receives a particular lane is established.

Each command normally prepares and captures independently. An optional --snapshot-root <absolute managed checkout> is admitted only if the exact checkout still exists and satisfies Original/custody; a process-scoped hold does not guarantee its survival across completed batches. Verify every published release receipt, source closure, ABI and channel through the session owner before composing the final set. A single combined invocation instead guarantees one selected cut but has a larger shared plan and does not guarantee cache reuse. No operation was run in this audit.

## Fastest trusted next selection

While Note is active and compiler disk is tight, no separate producer prequeue with guaranteed noninterference was established. After Note settles, one managed multi-ID browser-describe selection for flow and all nine listed extensions shares one source, owner preparation, jobserver and warm component lane. A trailing --snapshot-root is valid only for the exact still-existing, held, source-compatible managed cut under the issued owner; otherwise the owner must capture current source. No cut reuse or fit is guaranteed.

The native driver runs one Cargo pass per workspace/profile/target; workspaces of a profile run in sequence, profiles can use parallel lanes, and jobs and post-link stages stream as dependencies settle under actual capacity. Its failure path returns an error and may leave already staged partial outputs; verify every final receipt and session admission. Separate singleton invocations may reduce each selected plan but repeat preparation and capture and can lose source-origin lane affinity. The direct Flow Vite build first needs its descriptor-derived current catalog/session and managed artifact inputs, so it is not established as a useful noncompeting prequeue. No producer was started.
