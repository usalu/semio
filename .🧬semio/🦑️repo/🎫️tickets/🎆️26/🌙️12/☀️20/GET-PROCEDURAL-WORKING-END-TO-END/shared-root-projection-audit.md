# Shared root projection audit

The live value package reexports `semio_framework_value_snapshot_projection::shared_typed_root_projection` at `🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/🦀️.rs:9`. A recursive Rust source scan of the live value subtree found no macro definition, but found the authored invocation at `📽️projection/🧪️tests/shared-root.rs:40` and another persistent list test. The projection crate root exports no such macro; `SharedRootProjection` is a struct rather than an established renamed substitute. Evidence runs `20261220T150406252Z-83167-ev6gao` and `20261220T150419074Z-83640-qiuecr`.

The projection manifest declares `[[test]] name = "shared_root"`; that test uses JSON fixture laws and covers cancellation, unique deep root publication and retirement. It is the relevant focused native target after the coherent authored implementation is recovered. This audit did not compile or edit source.

## Current macro ownership

Live read `20261220T164551178Z-20180-qrhf1i` finds exactly one Rust macro definition in the value tree: `📽️projection/🔗️shared-root/🦀️.rs:35–37` carries `#[macro_export]`. `📽️projection/🦀️.rs:178` loads that module and the value package facade reexports the crate-root macro at line 9. The checked earlier native store text-io manifest now names the native decoding loan dependency; the old TypeScript authored-plan facade name was also absent on this read (`20261220T164612627Z-20390-aiyn2k`). No further definite missing or duplicate API was established in this scoped inspection. No compile or edit was performed.
