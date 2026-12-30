# XLSX formula classifier investigation

The XLSX base model vocabulary unconditionally declares `formula-classifier.rs` and re-exports `FormulaCellKind` and `FormulaScan`; the missing file is consequently a source-admission failure. The XLSX reference-work and workbook-formulas implementations use the classifier as an allocation-free, resumable physical-cell scan through `XmlRevisionView`, with shared formula master/follower classification and index matching. A replacement must honor the original snapshot, projected mutations, namespace lookup and bounded cursor transitions.

The path is missing from this checkout, g1-server, g1-m07, g1-m14, g1-m15 and the local named frozen trees. `repo replica restore --dry-run` found no recorded deletion candidate. Claim lookup did not report an owner, but its store read was incomplete. No original classifier source or independently validated complete replacement was located in this investigation. No source was changed; the missing module remains unresolved.


## Physical snapshot feature boundary

The vocabulary now defaults to `formula-scan`; the classifier declaration and re-export are gated by it. Workbook selection defaults to `worksheet-interaction`, which gates the editing/navigation modules and workbook epoch, and forwards formula-scan. Snapshot, shared-formula, worksheet-edit and physical-foundation dependencies use narrow edges, while shared-formula, worksheet-edit and physical-foundation retain explicit full defaults and forward their required full capabilities. The five existing selection structural submodules and root cursors have no observed references to those interaction modules; snapshot uses those structural paths.

Offline locked Cargo metadata with `--no-deps` succeeded. A bounded TOML check verified the nine relevant declared snapshot-closure edges disable defaults and each of the five full packages retains a default feature. A full Cargo feature tree could not be established: direct managed cargo tree was refused by the authenticated compiler ingress. `repo limits` still reports missing `#[path]` files even when their modules are feature-gated, so this is not evidence that the source-admission gate accepts the change. The limits invocation caused the normal background implementation promotion automatically. No compilation or Cargo.lock mutation was performed.


## Formula classifier contract discrepancy

The existing `🧬️mutations/↩️retained-inverse/formula-guard.rs` has a resumable physical classifier with seven outcomes and validates a shared formula `si` as a bounded unsigned integer. The separate `✏️editor/🧮️reference-work/shared-master.rs:24` compares `index_in` as equal-length raw byte strings. Thus equivalent unsigned-integer lexemes such as `01` and `1` would compare unequal under that consumer. The intended canonicalization or byte-identity contract is not established by the missing interface. A second unresolved boundary is namespace lookup under projected revisions: `WorksheetNamespaceCursor` reads the raw node attributes, while `XmlRevisionView` explicitly supplies projected `attribute_count` and `attribute`; applying the former to a projected view may disregard modified declarations. No classifier source was fabricated and the full-editor repair remains incomplete.
