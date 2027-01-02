# Detached parametric factory authority and admission

The three-file pinned overlay in parametric-factory-stage.ts is a handoff, not a mounted implementation. Its generated patch SHA-256 is bc8712e2c49270ee5834260aaaa780f8714952e6de0356608c822266bf6ff711. It registers the existing parametric definition in the app registry, exposes its existing module, and adds a distinct factory branch while preserving the original simulation branch. It does not expose a new mode tool or change the candidate guard.

## Authority and dispatch

The framework action-dispatch-and-start resolves an explicit tool ID through the app registry and validates the named window against the current view window instances. The staged branch requires a nonempty request window ID, requires the snapshot window ID to equal it, and requests EnergyResultsWindowConfigOwner through WindowConfigSnapshot.get. That getter verifies the window kind and the erased snapshot type. The original framework staging owner provides the request identity and snapshot. VariantTicket.from_queue checks that the original base revision matches, that a requested entry exists, and that its index is the actual requested entry; it also validates the admitted settings. The factory then passes that ticket and the original snapshot to for_document_variant. These are source-traced authority properties, not an executed native integration proof.

The branch calls the proposed journal::read_checked(source) before deriving the ticket. The journal owner reports that this exact signature is now mounted with Capacity, Malformed, and Sequence refusals, while the existing lenient read remains separate. Native testing is pending. Revalidate strict event-sequence behavior and error mapping before any coordinated mount. The factory must not introduce a second journal parser.

## Lifecycle blocker

The tool definition uses Resume and framework reconstruction can call the factory as Run. A checkpoint is refused, and a queue already in Running state is refused by VariantTicket.from_queue. However, a reconstruction before binding can still have a Requested journal and no checkpoint, indistinguishable from initial admission through the current request interface. Therefore the overlay is not safe to mount until the framework provides trustworthy initial-versus-resume admission and the full resumed lifecycle is implemented. A first-entry-only guard would not solve this ambiguity. The strict journal fold and any queue allocation also need bounded paid execution and cancellation or a documented existing admission contract before the factory can be considered production ready.

## Verification

The schema-backed neutral fixture exercises matching authority, missing and wrong window, wrong owner kind, stale revision, failed fold, Running state, and checkpoint refusal. The independent SQLite and Ajv fixture test, source anchor checks, exact patch application, and tree-sitter grammar checks passed in 20270101T114548296Z-95486-h41j09. They are not native execution and do not prove actual snapshot construction, retirement, or Rust type checking.

Current exact-preimage regeneration passed in 20270101T114726231Z-97252-tck6hm. The overlay source-boundary check passed in 20270101T114755141Z-97809-aiavhf: editor production 199945 bytes and 2676 active lines; editor tests included 260753 bytes and 3727 lines against limits 262144 and 4000; edit package production 74041 bytes and 1173 lines; edit tests included 114469 bytes and 1858 lines. The editor test-inclusive byte margin is 1391. Source closure does not resolve symbols or validate the future journal signature.

Before mount, add a native integration law using a real Results WindowConfigSnapshot and the normal factory entry, exercise requested and reconstructed states against the strict journal owner, verify exact original revision and ownership retirement, and run the actual registered test under approved capacity. Rebase all pins and repeat source admission after concurrent owner changes. No Cargo job or product mount was performed here.

After the journal owner reported the mount, the detached factory fixture and source admission passed again in 20270101T114821935Z-98386-20q4v7 and 20270101T114821935Z-98385-scb3sj respectively; the source counts were unchanged. The journal package itself is a separate closure.
