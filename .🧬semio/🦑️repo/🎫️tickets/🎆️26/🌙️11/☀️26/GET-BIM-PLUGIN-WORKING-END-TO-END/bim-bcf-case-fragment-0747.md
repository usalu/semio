# BCF case fragment for the frozen release

The exact `bim-bcf-case-fragment-0747.json` SHA-256 is `4d2f18b171b90ecf14e5cc05318bf969657a842b2f4e34e5921c59774fce6aa4`. Its two parent/postimage pairs and guest paths are in the fragment; postimage bytes are held by digest in `🗑️generated/sheet-objects`. They were independently resolved against the ordered AM stages, rff, ime, preview, export, compiler and the 0737 sheet draft; generation run `20261230T074742437Z-93757-dzi2mh`. The release test postimage differs from the live test because the parent has unrelated drift.

The source fixture is the existing `foreign.bcf`, SHA-256 `994f7a140c95a4d3e8139b95c4aa78c31a2ca1db0a458a03725ebd3e465cc918`. The regression reads its archive, changes the two fixture GUIDs in markup only, and writes a new archive in memory through existing `semio_framework_deflate` APIs. The completeness test is mounted by the v1 package whose Cargo manifest already lists that dependency. No new binary path or Cargo dependency is included.

The in-memory transformation, archive and UUID equivalence passed an independent Python ZIP/UUID and SQLite check, run `20261230T074807254Z-98981-60ehcl`; schema validation previously passed. The native Rust test has not been compiled or run.
