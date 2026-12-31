# Causal codec ownership

The 9e7599d3a2f2 native release log reports ten E0117 errors for `ToValue` and `FromValue` implementations on causal types compiled in the facade crate. The live facade no longer includes the text codec. The live causal core owns the five types and includes the same text codec source from `🔗️causal/🦀️.rs`, retaining all ten implementations in the owning crate. This change was already present when investigated; no codec files were edited.

A narrow `repo run semio-framework-replication-causal:test --source=live` did not start because that target is not declared. A fresh exact release build was started by the coordinator. Source inspection confirms the ownership correction but is not a substitute for that build.
