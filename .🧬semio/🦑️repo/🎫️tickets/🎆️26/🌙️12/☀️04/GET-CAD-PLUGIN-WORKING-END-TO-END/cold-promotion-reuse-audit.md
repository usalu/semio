# Cold promotion reuse audit

Run `20261217T103135319Z-75624-tiqusp` waited 62 seconds for its 2048 MB command grant. Its output then reported five nested kernel promotions, with no phase timings or completion records available in the bounded log. The log does not establish which individual operation dominates the cold batch or whether any source is repeatedly read.

The ordinary `promoteGroup` already creates one `createNxAuthorizerReadSessionV1` for the whole batch and passes that generation to each stage; staging concurrency follows the existing host-admitted policy, and the shared maps are released when the batch completes. Verified promotion likewise creates one shared generation for its group. Independent door and kernel closures, authenticated validation, and coherence checks cannot be removed solely on the evidence of this log. A per-stage profile of capture, validation, loader checks and publication is needed before choosing a further reuse change.

The subsequent read-only source inspection stalled on the filesystem; no additional managed job, source edit, or process control was performed.
