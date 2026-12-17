# Picker commit receipt recovery

DIN managed run `20261213T045640734Z-103-6oh5wu` failed in typed-ops with two unresolved direct `semio_plugin_decl_media` accesses and one mismatched `OperationId` versus `Commit`. The direct media crate is absent from typed-ops dependencies; suggested app re-export is not present.

The existing `PickerPublication` is the owner of the actual `Option<Commit>` and its admission pre-funds that option. Added its `mark_committed` method and used it at both existing post-publication commit sites, passing the actual operation and current committed revision. The child-group quote uses `size_of_val` on the exact owned option, preserving its existing charge and source/mount checks. No manifest or lockfile change. Each file was re-read against its exact preimage before writing.

Supported focused `repo cargo ... check --offline --locked -p semio-plugin-instance-typed-ops --lib` passed in run `20261213T050237313Z-5925-dw01u8`. The last site was edited after Cargo admission but before its crate compiled. This establishes native type coherence of compiler-read live sources, not exercised picker-publication or immutable source custody.

Live hashes at completion:
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🎟️natural-publication/🎟️picker/🦀️.rs`: `fbef52bb4da479aa9ada5eb611712e14bf043a9f00214b47f47ff35141d9b7c9`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/🪆️child-group/🦀️.rs`: `6581f6526c38dd9acafb7c5697d09f718cb0645b01545ae5391955f78aa56a06`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs`: `514f241dc79a5dd35725035fbe53800d79c237b2b69baae473846bde10bad711`
