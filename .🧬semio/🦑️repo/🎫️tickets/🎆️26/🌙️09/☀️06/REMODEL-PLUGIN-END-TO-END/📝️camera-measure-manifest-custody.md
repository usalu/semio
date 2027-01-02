# Camera measure manifest custody

The generated manifest header names `repo run @semio-tech/framework-rs:generate` as its producer. The owned schema projection row in 🧬️schema/📽️projection/📖️rows-t-z/🦀️.rs declares WindowMeasure version 1 and includes the Action variant. The projection Rust test `exports_typescript_bindings` validates metadata and compares its rendered output byte-for-byte to the checked-in manifest when SEMIO_TYPEGEN_OUT is unset.

A scoped search of the manifest and schema modules found no separate tracked receipt, lock or digest specific to this entry. This does not establish absence elsewhere or decide whether the schema row version must change. The normal generator and projection test have not been run; no build or generated file was produced in this audit.
