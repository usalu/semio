# Native Snapshot Pair Admission

R32 source root 83093a6b0617 declares pair staged_birth at the path 🌱️staged/🦀️.rs but contains no staged directory. The live subtree now contains the declared staged source. A literal-path scan of the live receiving subtree found no missing explicit path targets.

The repository Rust source closure reader reproduced process.source.unresolved-module staged_birth on the R32 pair and resolves the live pair to three sources. Starting at the live receiving root it resolves four inputs in default configuration and six in test configuration. This read-only preflight covers that concrete module subtree and test configuration; it does not establish a stable subsequent capture, every target feature, package admission or Rust compilation. No production or snapshot file was changed.

R33 source root 738ecdfe3adf passes the same repository closure reader for the pair (three inputs), receiving default (four inputs), and receiving test cfg (six inputs). Its rows report paths relative to the selected root, along with digests and byte counts. A wider advisory check can use captured unit entry paths and exact cfgs; generated or manifest-owned references require the reader’s genuine compiler-owner context, so raw source scanning cannot substitute for authenticated Cargo admission.
