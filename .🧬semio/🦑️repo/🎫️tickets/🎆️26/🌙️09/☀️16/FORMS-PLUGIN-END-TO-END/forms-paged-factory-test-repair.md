# Forms paged factory test repair

The live Forms editor test expected only setTryValue and patchQuestions. The factory constructor, TOOL_IDS, and publication contracts all declare those keys followed by openSharedLink and patchForm. The unit test expectation now includes the four keys in that order; production routing is unchanged.

The language-neutral forms-paged-factory-oracle.json and independent source assertion forms-paged-factory-oracle.cjs failed against the old test (20261227T120556304Z-74336-8yrk6l) and passed after the exact assertion change (20261227T120608562Z-76414-syqn1q). This is a focused static check, not a Rust compile. No heavy build was run.
