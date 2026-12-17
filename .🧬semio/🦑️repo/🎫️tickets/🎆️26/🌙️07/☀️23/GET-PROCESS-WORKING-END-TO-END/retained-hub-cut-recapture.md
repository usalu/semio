# Retained Hub recapture

The bare Hub `--source-cut` path calls `withCheckoutSnapshotV1({workspace,signal,omitGeneratedOutputLinks:true}, ...)`; a digest flag opens and holds an already managed cut and cannot incorporate later edits. No supported operation found derives a new authenticated cut by patching only selected rows of a previous one. A new live capture contains the complete currently selected source set and must be compared with the earlier cut before claiming only the intended repair changed.

The ticket-only `capture-hub-cut.ts` invokes the same snapshot method and options as bare Hub. It prints one JSON record with `held`, process id, short id, full digest and physical root only after scoped custody is acquired; SIGINT or SIGTERM releases the holder and lease. It does not handcraft a snapshot, receipt or identity. Run from the original workspace only when the resource owner is ready:

```text
repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/capture-hub-cut.ts
```

Keep the holder alive while comparing the old and new authenticated snapshot row sets and while the consumer acquires the cut. Use the complete emitted digest in the normal `repo ./📜️script.ts dev hub http://127.0.0.1:<port> --packages stdio,gis,space,process --source-cut=<digest>` command, with the flag last. Verify every intended repair row against current bytes and examine all other changed rows; the retained consumer verifies the exact held snapshot rather than proving it includes a particular fix.

A cached-Bun ticket-only test passed one test and nine assertions using an injected snapshot scope and SQLite digest-format check. It verifies option forwarding, one receipt and lease lifetime/signal cleanup without capture. The actual physical capture and Hub consumer were deliberately not launched. The 20 GiB setting is a snapshot-retention prune threshold, not a hard admission floor; actual free space and the live holder set still need checking before capture.
