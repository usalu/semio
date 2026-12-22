# 🩹 First Errors of `semio-framework-repo-test-file-plan` (tests)

Workspace `Cargo.toml`, revision `tree-20261221T1200`, checked on g1-m02 at 2026-12-21T17:33:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-fleet-tls -p semio-framework-repo-fleet-identity -p semio-framework-repo-remote-execution-status -p semio-framework-repo-fleet-output -p semio-framework-repo-fleet-readiness -p semio-framework-repo-capacity-command -p semio-framework-repo-disk-admission -p semio-repo-build-profile -p semio-framework-repo-sealed-status -p semio-framework-repo-consent-door -p semio-framework-repo-cli-resident-client -p semio-framework-repo-resident-drain -p semio-framework-repo-claim-command -p semio-framework-repo-build-reporting -p semio-framework-repo-bench-comparison -p semio-framework-repo-source-materialization -p semio-framework-repo-command-build -p semio-framework-repo-source-inventory -p semio-framework-repo-cli-leases-command -p semio-framework-repo-test-file-plan -p semio-framework-repo-test-file-contract -p semio-framework-repo-typecheck-command -p semio-framework-repo-typecheck-observations -p semio-framework-repo-typecheck-planner`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:61)

```text
error[E0425]: cannot find function `manifest_path_limit` in module `workspace`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:61:57
   |
61 |                     if self.manifests.len()>=workspace::manifest_path_limit(){return None;}
   |                                                         ^^^^^^^^^^^^^^^^^^^ not found in `workspace`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🏃️run/🐹️go/🦀️.rs:97)

```text
error[E0425]: cannot find function `go` in module `runner`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🏃️run/🐹️go/🦀️.rs:97:28
   |
97 |     let observed = runner::go(file, manifest, &mut read)??;
   |                            ^^ not found in `runner`
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:106)

```text
error[E0599]: no method named `manifest_observation` found for mutable reference `&mut Evidence` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:106:44
    |
106 |             let Some(observation)=evidence.manifest_observation(&manifest,read,cancelled)? else{continue;};
    |                                            ^^^^^^^^^^^^^^^^^^^^ method not found in `&mut Evidence`
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🦀️.rs:152)

```text
error[E0599]: no method named `observe_optional_file_facts` found for reference `&Workspace` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/🦀️.rs:152:15
    |
152 |     workspace.observe_optional_file_facts(path,MAXIMUM_METADATA,cancelled).ok().map(|facts|facts.is_some())
    |               ^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
help: there is a method `observe_optional_bytes` with a similar name, but with different arguments
   --> 🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🦀️.rs:414:4
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🧪️tests/🦀️.rs:3)

```text
error[E0432]: unresolved import `super::go`
 --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🧪️tests/🦀️.rs:3:32
  |
3 | use super::{cargo,case_feature,go,Selection};
  |                                ^^ no `go` in `runner`
```

## Error 6 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:61)

```text
error[E0425]: cannot find function `manifest_path_limit` in module `workspace`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:61:57
   |
61 |                     if self.manifests.len()>=workspace::manifest_path_limit(){return None;}
   |                                                         ^^^^^^^^^^^^^^^^^^^ not found in `workspace`
```

## Error 7 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🏃️run/🐹️go/🦀️.rs:97)

```text
error[E0425]: cannot find function `go` in module `runner`
  --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🏃️run/🐹️go/🦀️.rs:97:28
   |
97 |     let observed = runner::go(file, manifest, &mut read)??;
   |                            ^^ not found in `runner`
```

## Error 8 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:106)

```text
error[E0599]: no method named `manifest_observation` found for mutable reference `&mut Evidence` in the current scope
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/⌨️command/../🧭️runner/🦀️.rs:106:44
    |
106 |             let Some(observation)=evidence.manifest_observation(&manifest,read,cancelled)? else{continue;};
    |                                            ^^^^^^^^^^^^^^^^^^^^ method not found in `&mut Evidence`
```
