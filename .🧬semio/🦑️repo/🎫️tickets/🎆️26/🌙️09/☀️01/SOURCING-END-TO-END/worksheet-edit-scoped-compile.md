# Worksheet Edit Scoped Compile

Command: `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-s-artifact-stdio-xlsx-base-worksheet-edit --lib`.

The consistent snapshot receipt `sha256:8801becd5407aa3da842a1173e0718371c157ba8900bf4e05086990df12cf324` identifies `/Users/ueli/.l/3f08/s/repo-2`. Its `capture-metadata.rs` SHA256 is `575e8f9e7bcdc1d3e4c7b348a1a5f18734e70860566fa316cb23b3abe2ce1864`, exactly the requested live version.

The check terminated before reaching worksheet-edit: `semio-s-artifact-stdio-xml-schema` failed with E0432, unresolved import `semio_s_artifact_stdio_xml_snapshot::XML_DOCUMENT_SCHEMA_LEAVES`. The captured XML schema `🧬️schema/🦀️.rs:51` imports that constant; the live XML schema at the same line now defines it locally, so this exact captured blocker is no longer present in live source. Cargo reported 273 snapshot inputs changed during the run, including Cargo.lock. This run does not establish whether either worksheet-edit version compiles.

The live file subsequently changed; the parent reported newer SHA256 `1153b42ade0769c94327ad3112482cca9b1d0e940b2b8ce4bad7c8c95586b4c5`. This running check applies only to the earlier captured `575e8f…` bytes.
