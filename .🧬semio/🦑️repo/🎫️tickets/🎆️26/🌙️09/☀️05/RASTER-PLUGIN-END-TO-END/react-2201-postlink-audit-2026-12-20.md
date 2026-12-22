# 2201 Post-Link Publication Audit

At 23:19–23:20 the managed log reported 432 compiled units, 673 reused, one component staged and two stages running. Both reported compiler-writer headroom waits: 4.00 GiB needed with 3.64 GiB free; one observation said another collector held the unit cache. The status did not identify each stage by name, so their exact individual actions are not established. No compiler or verifier was started by this audit.

The model publisher selects sourceCutProductsRootV1(store.root, sourceDigest) when issued component source custody exists, stages the immutable model generation and promotes its head (model owner lines 140–145). Normal prepared playground captures an owned cut and supplies its prepared proof to component closure even when no explicit --source-cut flag is given. Thus the expected head is <products>/c/<actual-full-source-digest>/browser/prototype/component-models/76f9c4358ca90be0d3e5e166/head.json. A head is not reader custody: verify receipt, source evidence and binary through the issued model reader.

No alternate safe materialization path is established while normal admission waits. Existing managed reclamation and subsequent normal retry are the supported options subject to current custody; do not remove files manually or substitute a browser core module for the component.
