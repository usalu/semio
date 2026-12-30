# Native plugin reload deferral

The sole production call passes a selected BTreeSet, a Vec of (plugin, dependency IDs), and a BTreeSet of blocked owners. Searches found no authored implementation elsewhere. The caller treats unchanged resident plugins, open sessions, active actors, and import transfers as blockers; graph edges combine resident and incoming manifests.

The partition walks dependency edges from blocked owners, adding reverse edges only between selected plugins so connected changed plugins retire as a group. An unchanged blocked dependency does not prevent an otherwise safe dependent from reloading. Unreachable selected plugins remain safe; selected plugins reached through blocked owners and selected groups are deferred. Cycles, missing graph entries, and duplicates are handled.

A language-neutral seven-case fixture covers isolated selections, blocked owners, selected chains, unchanged dependencies, transitive blockers, cycles, and unknown owners. Before implementation, the Rust fixture failed to compile because the module was absent (repo run 20261227T030949975Z-16301-inxkgw). The focused Rust test and the graphlib preorder oracle both passed all seven cases (repo run 20261227T031102811Z-34028-ath25b). No broad Cargo build was launched; full preview verification remains required.
