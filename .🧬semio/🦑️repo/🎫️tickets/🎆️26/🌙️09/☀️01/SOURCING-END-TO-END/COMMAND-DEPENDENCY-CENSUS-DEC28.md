# Active command dependency census

The commands crate mounts twelve current handlers. A read-only cfg(test) source closure census finds no reference to semio-s-artifact-sourcing-curation-transfer, and none of these handlers calls the stock CSV transfer API. The manifest no longer declares it: after the prior queued descriptor terminated before capture, the coordinated batch removed transfer and 20 other unreferenced direct dependencies from the command owner.

The lexical zero-reference list is not by itself a safe pruning list: the mounted payloads derive DslRecord, and its generated implementation references semio_framework_dsl_record even though no mounted source names that crate directly. Retain generated-code and unit-test dependencies until they have been independently accounted for. No compiler or Cargo metadata was run.

The active host test and WASI source scans found no undeclared direct `semio_*` paths after pruning. The DslRecord macro owner and its generated-code dependency remain, as do the value derive, JSON pack owner and serde_json dev dependency. Focused source tests passed 6/6 (91 assertions). This lexical and macro-source audit does not replace Cargo metadata or a native compile and does not establish that no unrelated dependency path reaches transfer. No native compiler was run.
