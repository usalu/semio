# Retained publication source binding

The retained Hub session requires the published pointer's source digest to equal the retained source receipt. The previous closed command and pointer schemas and native publisher omitted that digest. The TypeScript parser and receipt token reconstruction also omitted it.

The publication command and pointer now carry an optional, non-null validated digest. Candidate publication derives it while holding the Host's retained source scope and verifies that the supplied source root is that scope. The native publisher persists it in canonical pointer bytes; the receipt verifier includes it when reconstructing the pointer token, and the current reader preserves it. Existing non-retained publications omit the field.

Focused source-cut-wire, independent neutral receipt oracle, and retained source custody tests were submitted through `repo test-file`; admission was waiting for memory capacity when this report was written. Rust wire tests and full integration remain to be verified.

The lightweight rerun exposed a production receipt resolver that treated the Hub directory as the repository root. After correcting that root, the wire, receipt and retained session suites passed 14 tests with 75 assertions. A separate [physical pointer check](hub-publication-pointer.test.ts) matched the Ajv verdicts for missing and valid digest, null, uppercase, and extra fields. That check and the receipt recheck passed two tests with 18 assertions. Official schema catalog generation is queued.

The private retained isolated publisher now obtains the digest through the actual candidate Host and matches the producer's retained root before publication. Its focused test exercises exact digest propagation and refuses mismatched roots before publishing. The same test suite exposed a separate routing inconsistency: pinned release acceptance selections were excluded from private source scope despite reaching the owned CAD route. The source policy now recognizes the existing exact pinned-release acceptance predicate. The complete source-scope suite passes: 4 tests, 34 assertions, using `repo tools exec --light bun -- test`.

The live source-cut fixture now uses the runner's artifact directory with a system temporary fallback instead of a removed ticket path. The retained producer test recognizes the actual exported API and directly checks that the real producer rejects a forged Host, preserving its source, asset and actor assertions. The two suites passed 13 tests and 124 assertions with scratch in this ticket's generated directory.
