# Renderer 7a direct dependency preflight

The e7f renderer log named 194 source-admitted units; all 194 package names mapped to Cargo manifests in retained root `/Users/ueli/.lv/o/3f08/c/7a1e4fc220ed`. That cut's `semio-framework-replication-frames` manifest explicitly includes `semio-framework-pack-json` under dependencies, the exact edge missing in the previous E0432 failure.

A read-only source scan compared explicit `semio_framework_*::` references in each library root, recursively resolved literal `#[path]` and `include!` source files, and checked conventional module paths against that package manifest. The initial ten apparent gaps were test-only paths or exported macro definitions. The five macro expansion sites in this set were traced to their consuming packages; those consumer manifests declare the referenced edges. No further verified missing direct dependency was found.

This is a bounded preflight, not a Rust type check. It does not evaluate macro-generated imports, features or conditional compilation, nonliteral includes, all Rust path resolution forms or prove the complete 7a compile. No build or source edit was made.
