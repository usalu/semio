# Vendor Verification Scope

`publishComponentBrowserV1` acquires `withRepositoryArtifactV1` and `withRepositoryArtifactTaskV1` separately for each component. It copies that reader into a separate scratch directory, probes the copied vendor files, then rechecks the reader before publication. No caller-held artifact generation spans the module probes. A shared path-keyed digest would therefore conflate independently held generations, and reusing a digest of the published artifact would not authenticate each scratch copy.

The other repeated module inventories delimit mutation-sensitive checks. The inventory used to verify final cores precedes a later fresh inventory used to capture the browser receipt. Combining them would miss files introduced between those boundaries. The pre-publication and post-publication hashes likewise validate distinct custody boundaries. No safe, measured alternative was established within the assigned materialization scope; no implementation or performance claim was made.

A safe multi-probe design first needs a build-level held vendor reader and a verified immutable artifact generation, plus an explicitly authorized mapping from the held bytes to each module's isolated scratch input. Its lifetime, cancellation, mutation refusal, source-cut selection, and cache key must all be tested.
