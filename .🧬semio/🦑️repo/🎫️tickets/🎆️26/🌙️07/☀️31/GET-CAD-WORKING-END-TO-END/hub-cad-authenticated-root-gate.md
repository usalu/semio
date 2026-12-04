# Authenticated CAD Root Gate

The named gated Vitest scenario in the existing two-client-document suite uses the first-party isolated Hub owner and CAD-only trusted catalog producer, whose component request uses the real release profile. Materialization alone does not publish a current generation; the gate calls the existing native compare-and-swap publication function and requires its verified producer provenance before starting the private Hub. The gate requires live artifactAuthority readiness and both open-plan features, provisions and signs in two distinct accounts, creates and shares a private space, and requests real CAD artifact creation against the exact published generation.

Each account independently obtains and exchanges its own parsed open plan. Both plans must identify the newly created root, the actual selected catalog package/component and descriptor receipt, target kind/schema/dialect and same descriptor digest and checkpoint. The two real sockets must authenticate, receive Welcome for that root and receive a Session, with distinct actors. The creation status contract does not expose a checkpoint ID; the check compares the two plans' checkpoint to each other and binds their scope and artifact coordinates to the real creation result. No member edit, mutation, or replay is claimed.

The explicit HUB_CAD_ROOT_E2E=1 flag is forwarded only for the two-client-document owned runner. Target this named scenario with the existing two-client-e2e sqlite runner and a Vitest name filter so it does not run the broader collaboration case. The real producer is retained and performs the usual preflight; this is not a prebuilt or synthetic catalog. Native publishing and credential state are confined to the isolated host data root. No live test or build was run here: the assertions are authored and their result remains unknown.

The focused source check failed before registration and passed after it; Bun parsed the new test, its registration, the publication export and flag-forwarding runner. These checks do not prove compile-time type correctness or runtime behavior.

## Isolation and invocation review

The low-level native compare-and-swap publisher is private again. The only new exported publication helper creates a fresh candidate Host itself, materializes the requested generation inside that Host, publishes there with an empty expected pointer, and retains that exact Host and producer receipts until its callback finishes. It cannot target the parent Host or its retained development data. The runner receives the selected candidate, not the parent.

The repository-owned route, derived from the project target and script argument parser, is:

```sh
HUB_CAD_ROOT_E2E=1 repo run os-hub-ts:two-client-e2e --configuration=release --exclude-dependencies -- sqlite long --testNamePattern="authenticated CAD root"
```

This selects the existing two-client file and its named test while carrying release mode to the actual Hub producer; CAD component materialization also requests release explicitly. A direct invocation of the BundleScript from its package folder was checked and refused with “Original parent Script process invocation required”, so it is not a standalone shortcut. Dry-run planning of the project route was queued behind another graph slice and was cancelled; the command is source-derived, not execution-proven.

The targeted repo typecheck captured a consistent source snapshot but its compiler ended by SIGTERM before diagnostics, so there is no typed success or failure verdict. The focused source test passed and Bun parsed the changed TypeScript sources after the isolation change. Contract review checked the declared profile, creation status, open-plan scope, checkpoint and socket-grant structures against their source definitions. No full e2e or producer build was launched.


## Distinct-author reconnect

The genuine isolated CAD root smoke now closes the authenticated socket of author B and waits for its close, obtains a newly parsed plan and socket grant for B with a distinct client-instance ID, checks that the original B token remains distinct from A, that both B grant actors remain distinct from A, and that the complete checkpoint and descriptor digest match. It then opens the real Hub socket for B and requires its new Session. The original verified release catalog, genuine artifact creation, scope checks, accounts, and signed invocation remain in force. If this gate passes it will prove visibility of the same genesis to a new authenticated B session; it does not prove a browser reload, shared edits, disk persistence across Hub restart, paid child read, member routing, or member replay.

The schema-backed neutral reconnect fixture has five positive and refusal rows. Its focused Bun test passed one test and 11 assertions, validating the fixture with Ajv and comparing the identity decisions with an independent SQLite expression. The existing Python source gate passed with explicit close, replan, check and session ordering, and Bun parsed the smoke source. These are isolated contract and syntax checks, not a Hub runtime pass or TypeScript typecheck.

The existing `hub-cad-authenticated-root-live.log` records source digest `abf70db68740` for a command reading the live working tree; its tail reports 1,107 changed files and graph publication-headroom failure 809b615a. It gives no evidence that the revised smoke loaded or ran. A fresh genuine release producer and isolated authenticated two-client execution remain required. Browser client reload with a shared committed edit, real persisted replay after reconnect and the authorized child/member path remain separate product gates.
