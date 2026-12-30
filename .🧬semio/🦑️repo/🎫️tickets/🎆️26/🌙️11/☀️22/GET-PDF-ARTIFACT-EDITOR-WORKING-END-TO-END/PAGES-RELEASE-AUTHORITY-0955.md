# Verify the release before scheduling browser work

The watcher previously recognized the staged site from a preliminary seal check and core-proof file presence. The final reconciliation checked the compiler capture later. The watcher and reconciler now use one authority check before reading or scheduling browser evidence.

The shared check requires a successful Cargo capture, binds the PDF component proof and named site seal to its exact digest, and verifies the entire physical stage. The same inventory pass compares every recorded PDF core's delivery digest and byte length. A mismatched or missing core, failed compiler receipt, swapped stage or modified asset refuses admission. Browser results still bind the same site and capture digest and each individual evidence file.

Ten neutral cases passed the Node check and independent SQLite decisions. Node verified all 245 assets of the original R5 stage against its exact seal and current core ledger. Python independently identified the same successful capture and checked delivery bytes for all three PDF cores. The tests did not launch a new browser or change the Pages checkout.

[Failure controls](static-release-authority.json) · [Independent oracle](static-release-authority-oracle.py) · [Sealed browser coverage](SEALED-PAGES-ACCEPTANCE-0945.md)

## Browser stage continuity

The acceptance CLI now uses the same list for gate validation and help, exposes the split startup and thumbnail gates, and rejects symbolic links at the stage and entry point. The browser runner retains the verified stage inode, device, mode, size and nanosecond time metadata for each file and directory. It checks those records after opening the loopback host and after final content verification. Changes during acceptance leave the run receipt without a stage identity. Receipts publish atomically.

The portable cases separate content equality from physical continuity. A stable stage passes. An in-place edit followed by restoration, an identical replacement inode, and an added-then-removed file all match the original content seal, but independently fail physical continuity in Node and Python. Fifty-two focused authority, planning and evidence tests passed at 10:19 UTC. The actual PoC stage still verified by exact seal in the Bun dry run, and both symbolic-link CLI controls failed before creating output. The new browser gates remain queued for the rebuilt stage.

An identical receipt retry now verifies the existing regular file through an open descriptor and rechecks its filesystem identity after the read. The fixture reproduced acceptance of an equal-content symbolic link before the change. It also exposed the expected metadata change when a concurrent publisher releases its pending hard link, so a failed stability check may reread once. The final source passes 53 focused Node checks, two corresponding Bun controls, 100 independent three-writer retry runs, and the Python filesystem oracle.
