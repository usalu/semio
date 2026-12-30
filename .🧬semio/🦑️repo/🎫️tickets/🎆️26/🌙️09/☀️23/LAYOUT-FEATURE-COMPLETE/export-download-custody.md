# Layout export download custody

The retained PDF, SVG, PNG and package download routes use one output queue. Encoding transfers each chunk before sealing the queue, and the retained download wrapper gates the handoff on cancellation and completion. The audit found a reproducible ownership-state defect in the shared job. `commit_ready()` continued to report that a download was ready after the receiver took its only queue. The original-work entry point could also return `Ready` on a subsequent call with the queue already gone. Starting cancellation retirement after sealing left the same readiness flag true.

The live job now requires the output queue to remain present and the job to remain open before reporting readiness. A repeated original-work call after handoff returns an ownership error. The existing wrapped successful handoff and original close ladder continue to own their respective transitions. Codec bytes and the frozen POC cut were untouched.

The language-neutral fixture covers an unfinished encode, a sealed eligible queue, a completed handoff, cancellation retirement after sealing, a previously delivered publication and a closed owner. The standalone proof compiles the live readiness predicate and exercises these six states. It failed before the fix at `taken` with expected `false` and actual `true` (`20261227T083208847Z-29360-ju74pk)), then passed all six cases after the fix (`20261227T083317768Z-36671-yq08nc`). A native unit test additionally prepares real sealed queues, checks repeat advancement after handoff and exercises the close ladder. Touched Rust sources passed pinned compiler syntax checks (`20261227T083317771Z-36670-ralzhe`). The full native unit suite was not run. This is a queue lifecycle test with no encoded-payload changes to compare using a file parser.

Run the standalone proof from the repository root with the ticket and Layout export directories bound to `TICKET` and `EXPORT`.

```sh
repo tools exec --light python -- "$TICKET/layout-download-custody-probe.py" "$EXPORT"
```
