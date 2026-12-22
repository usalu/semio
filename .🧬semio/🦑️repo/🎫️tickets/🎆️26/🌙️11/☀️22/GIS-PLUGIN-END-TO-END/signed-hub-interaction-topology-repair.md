# Signed Hub Interaction Topology Repair

The retained signed Hub compiler reached `semio-plugin-instance-render` on cut `ed837ed238959131595e2691d46b760621fe97de52d1225d6270a1769b5ceeba`. It stopped with Rust E0599 when the renderer called `A::snapshot_interaction_topology()`. The `ArtifactApp` declaration exposes the async `interaction_topology` callback with document and configuration views. A source scan found no declaration or implementation of the snapshot callback.

The renderer now obtains both views through the existing refresh path and calls the declared callback. It retains the document/configuration generation pair as the memo key and preserves the same render context and fault mapping. The compile failure is recorded in `20261220T122557383Z-36723-qoqrkg`. A source-contract probe reproduced the undeclared method on the old body in `20261220T122643042Z-41662-j1p7o2` and passed on the repair in `20261220T122658964Z-43452-k75i8w`.

A fresh retained-Hub run started at `20261220T122658997Z-43453-zc6qed`. Full signed launch, archive and package-index acceptance remain pending.

The language-neutral fixture `interaction-topology-generations.json` covers seven reads, including repeated generations and independent document-only and config-only advances. SQLite window functions matched every expected rebuild decision and both inputs to the topology in `20261220T122811733Z-50076-nuejp5`.

The fresh signed supervisor was admitted at 12:55 UTC with 1,024 MB and retained cut `7037eab161797443e409b00844485d0e05aed6f5c47f00ca5335a6cb369ab01c`. In `20261220T130157307Z-80015-jfg4dg`, the held interaction source matched live bytes, called the declared topology callback, and contained no reference to the removed method. The signed compiler is now waiting on its native host-capacity reservation. Its owned log is `supervisor-1797771350224-45540-hub.log`.

At 13:52 UTC the signed Hub owner compiled `semio_plugin_instance_render` from held cut `7037eab16179` and emitted a new optimized release library. The exact artifact is captured in `20261220T135220942Z-96913-mlv80l`. The renderer compilation blocker is resolved. The Hub is still compiling its package graph and has not produced a serving origin.
