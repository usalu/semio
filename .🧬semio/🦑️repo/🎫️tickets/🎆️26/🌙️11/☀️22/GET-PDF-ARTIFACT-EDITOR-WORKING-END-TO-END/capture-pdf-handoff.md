# PDF snapshot capture handoff

`capture-pdf-handoff.ts` is an optional ticket-owned capture helper, not a product launcher. It calls the public `withCheckoutSnapshotV1` owner, with the playground's root entry selection, generated output and dependency-stage link omissions, tolerant capture and default full, lenient Cargo lock settlement. It obtains Cargo's home from the declared current Rust partition and compiler layout, refuses if its directory or registry index is absent, and forwards settlement notices to stderr. Directory existence is not proof of a mounted, healthy image or a complete offline registry; unresolved locks remain reported under the normal lenient policy.

Run from the repository root through the normal capacity owner, for example:

```sh
repo capacity run --memory=2048 --cpu=1 -- repo tools exec bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/capture-pdf-handoff.ts' 600
```

After capture and scoped custody are established, one JSON line on stdout names the digest, snapshot ID, origin, root, real physical root, declared and real catalog paths, holder PID, and hold duration. The helper keeps the snapshot held for the specified 1–3,600 seconds (default 180), or until SIGINT/SIGTERM. Start the regular retained playground launcher with the emitted `--source-cut=<digest>` while the helper remains alive; wait for that launcher to acquire its own retained snapshot custody before ending the helper. The outer capacity reservation remains held for the helper's entire lifetime, including handoff. The normal launcher still validates the snapshot, catalog, overlay, preparation inputs and issued proof; the helper does not mint that authority. Full capture, the catalog contents, offline completeness and the retained build have not been verified by this fixture.

The structural test uses a tiny actual snapshot with the public scoped holder, independently checks the digest length through SQLite, verifies the receipt and physical catalog, and confirms cancellation settles the handoff. Managed light Bun run `20261216T065029459Z-34958-0dmv5l` passed 1/1 with five assertions. No full repository capture or playground was launched while preparing this helper.
