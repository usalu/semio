# Isolated peer pair review

The diagnostic is blocked: the two observed local preimages matched the recorded bases, but there is no independently authenticated common accepted cut. It emits no proposal in its real entry point, makes no changes to source or store, and has no option to supply a pretend authorization. The retained journal receipt is pinned by SHA-256 and the exact two recorded g1-m10 events, their source positions, hashes, sizes and HLCs are checked. Neither event has a remote change-set marker. The pairing is a local review scope, not a claim that the peer made a transaction.

The ticket inputs `peer-pair-batch.py`, `peer-pair-batch.schema.json`, `peer-pair-batch-test.py`, and `peer-pair-batch-check.cjs` model only this schema/fixture pair. The receipt is `🗑️generated/held-ledger-live-tail-0658.json`; its digest is `8ebeac0c5e6a52b0bec9593ec1e3bb0932470ab0f0168f27185a2c3bcf2b93f3`. The diagnostic bounds its receipt read and hashes each local regular preimage with a final-component no-follow open and before/after identity and timestamp checks. Platforms without that no-follow primitive fail closed. Parent directory identities are not anchored and preimages must be checked again at any eventual commit.

Run from the repository root:

```text
repo tools exec --light python -- '<ticket>/peer-pair-batch.py' '<ticket>/🗑️generated/held-ledger-live-tail-0658.json' .
repo tools exec --light python -- '<ticket>/peer-pair-batch-test.py'
repo tools exec --light node -- '<ticket>/peer-pair-batch-check.cjs' '<ticket>/🗑️generated/peer-pair-synthetic-proposal.json'
```

Replace `<ticket>` with this report's containing directory. Diagnostic run `20261227T070809398Z-29506-mpo17a` returned `blocked`, `no-independent-accepted-cut-authority`, two matching preimages, and `remoteSet: null`. Test run `20261227T070809398Z-29505-ikjrfm` passed missing-authority, synthetic positive and four negative cases. Independent AJV validation of the synthetic proposal passed in run `20261227T070613929Z-13555-sf6b83`. The generated synthetic proposal is test data only: its all-`a` cut digest is not a real cut or authorization.

The verifier callback used in the test is a placeholder interface, not an implementation of authority. The historical receipt's pinned digest detects a changed receipt; it is not a signature, a fresh journal re-read, or proof of a common accepted fold. This run does not revalidate the peer blob bytes. Before any real proposal or atomic installation, an actual authority must establish the same current authenticated accepted cut and both accepted winners, verify their bytes and provenance, and prove safe destination identities and exact preimages at commit. A real durable atomic pair transaction and crash recovery also remain unimplemented. These gaps prohibit deploying this model as an intake or clearing the publication hold.
