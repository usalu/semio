# Native Name control batch

`native-name-control.cjs` is a ticket-only, admission-aware launcher for the current hidden Name implementation. Its read-only verification is:

```text
repo tools exec --light node -- <ticket>/native-name-control.cjs --verify
```

The verified launcher starts the following ordinary owner path only when explicitly passed `--run`:

```text
repo tools exec --light node -- <ticket>/native-name-control.cjs --run
```

The launcher invokes `repo capacity run --memory=1800 --cpu=1 -- repo cargo --store=shared --configuration=release --parallelism=1 --capture=<unique-ticket-generated-file> -- test --manifest-path <IFC-workspace>/Cargo.toml --locked -p semio-s-artifact-stdio-ifc-4x3 --lib editor::name_cas:: -- --test-threads=1`. This uses the same retained one-core grant and locked release ingress as the earlier successful check. The fixed memory figure is the reviewed control envelope, not a guarantee of admission. Warden can wait or refuse; the launcher never bypasses it. Both source identity evidence and Cargo's owner capture are written under this ticket's generated directory.

The one filter selects nine current library tests, including the original registered dispatch, controller authority vectors, unique selected entity, source/revision/instance staging checks, localized body and paid cancellation/retirement. It requires the complete nine named `ok` results, the harness summary `9 passed; 0 failed`, a successful process exit, unchanged tracked source identities and an untruncated output. A zero-test result, generic process success, refused grant, cancellation, source change or missing output is not acceptance. It executes the unmodified baseline, not the stronger ticket-only terminal-cause patch: the current registered fixture can accept an unrelated dispatch/settlement failure for its negative cases, as documented in `native-name-command-terminal-acceptance.md`.

The launcher fences the earlier 53-file IFC editor/manifest/lock inventory plus the previously diagnosed space-member dependencies and current selection-owner pins: 63 unique paths in the verification cut. It pins the IFC lock and the three current Name files to explicit hashes, records hashes before and after the managed run, and refuses a changed cut. This finite set is not a complete transitive Cargo source closure, an immutable snapshot, or proof against a transient edit restored between reads. The Cargo owner capture, toolchain identity, actual source ownership and concurrent claims must also be assessed; retain the managed terminal receipt. No mounted selection actor, acknowledged render node, A→B→A selection-generation V3 test, browser interaction or production source overlay is present in this batch. The V3 candidate is not live and cannot honestly be claimed as an executed selection fence.

Read-only verify `20261228T181356484Z-66190-o6utaa` passed four explicit pins, 63 source rows and digest `555f72d406045c3b28dd8b363ba9bbda785b6285833a2dfd2dd9b690ea0a2b70`. Comparison `20261228T181145104Z-63503-79u0bf` with the earlier successful 53-file library check shows three newer Name source files, so that older result does not compile-proof the present cut. Current IFC workspace lock is `5a7428353cee46665c6d2181892218c865e22e74d34b88e588aa79378fd27061`. The fresh Warden sample had 3276 MB floor, −203 MB headroom and 1239 MB reachable, below this batch's 1800 MB envelope. **No test or compiler was launched by this specification or verification.**
