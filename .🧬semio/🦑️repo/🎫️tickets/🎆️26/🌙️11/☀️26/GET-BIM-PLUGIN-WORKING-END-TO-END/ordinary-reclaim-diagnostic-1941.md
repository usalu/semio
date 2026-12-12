# Ordinary reclaim phase diagnostics

Ordinary dependency and Rust reclaim runs `20261210T193509293Z-61858-vezqsw` and `20261210T193557268Z-62332-64zhk8` returned `reclaim-failed` without an operation phase. Existing GC code and two fixture tests already expected an optional phase observer, but the schema and maintenance implementation were absent. `20261210T193658708Z-62890-2wusiu` reproduced the missing observer in focused tests.

The schema now defines a closed phase-only object. The ordinary owner wraps native port operations, collects at most eight fixed phase labels without retaining or exposing exception text, then emits them only after the control cancellation check. The registered reset entry prints structured phase-only notices; existing GC callback uses the same contract. Reclaim outcomes, lease acquisition/release, cancellation, underlying operation and rollback are unchanged. Observer callback failures are ignored and cannot replace the underlying operation result.

Focused live-source run `20261210T194049496Z-64822-h3bsz9` passed eight tests and 193 assertions, including SQLite phase parity, cancellation, ordinary entry routing, secret rejection, the actual synthetic in-memory reclaim port with primary and cleanup failures, online reclaim, serving-store protection and pressured executor cases. Fifteen other tests were filtered out, including tests that invoke real image operations. Ajv validated the 14 permitted phases and rejected unknown or secret-bearing fields in `20261210T194107849Z-64987-xmhake`. No live maintenance or raw platform image command was run; this is not a full typecheck or captured-source test.

Exact live source hashes at `20261210T194119702Z-65091-jtwlpy`:

- maintenance owner: `ef566c8c95e26e5fa06024d382b387527f45e679f0dac8771c51d204eadd3311`
- registered reset script: `873601b4d8889fce1c2724957975e9a0d8c63037b2a65ad598fe16abb45e4438`
- reset schema: `c68cd000a9eb8fde85f170f15744f30a1e21392a2e26b8a8e5b7eee2baddded9`
- focused test file: `f49924606842bddb757848931831c95d78c8859fbbfe37b3b37c752f05425dcd`
- pre-existing diagnostic vectors: `d0dd857af3f21fccc7269ba712b276d372875bbad4cb108bacde6b6e3ea4aa0b`
