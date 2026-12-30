# Browser Store group lifecycle

Browser group retirement keeps the exact dynamic owner until disposal succeeds, preserves validated group metadata, and suppresses automatic Store reconciliation. Explicit group and individual restoration stage the current immutable Store record through the existing batch transaction. Store, local catalog, and scoped Hub sources carry distinct custody; Hub generations must agree and scoped Hub selections reject Store/local candidates. Current Store record and local URL snapshots are checked again at publication. The shell updates extension projection and splice registration on retirement and publication.

Portable generation-source scenarios are in `plugin-reload-generations.cases.json`; `plugin-reload.test.ts` passed 17 tests via the repository Bun tool. The coordinator's emitted Worker Chromium proof covered Store pointer replacement rejection, Store-only staging, group retirement, suppression, and restoration; rerun after final worker changes.

TypeScript and wasm compilation were not admitted by the repository scheduler: this session already had twelve capacity requests waiting. Store authority is rechecked against the most recently reconciled roster; a remote Store pointer mutation not yet reflected in that roster is not independently fenced at synchronous publication. The host currently exposes no cross-process Store generation grant.

## Final Store settlement read

A Store-bearing browser lease now triggers a detached Store roster read with a 30-second deadline. Its cancellable host request is owned by an abort-on-drop guard. The response is parsed with the same typed validation used by normal reconciliation, synchronized to the worker, and the next shell poll repeats group membership, dependency closure, resident identity, and retirement preflight before committing. Scoped Hub leases keep their own grant path. This fresh read narrows the authority gap but is not a shared cross-process lock: a later Store pointer mutation can still race synchronous publication.

`browser-store-roster-proof.ts` passed six portable roster cases against the WGPU dynamic extension parser and checked source-level detached admission invariants. The Rust twin test was added but its repository compiler gate was not admitted by capacity.
