# 📏 AC1018 LINE object frame

Added a standalone typed R2004 LINE writer with exact R2000+ coordinate, thickness and extrusion fields, common data and layer handle, framed with the R2004 object writer. The deliberately narrow profile accepts model-space, ByLayer color/linetype/plot style, no owner/reactors/EED/extension or unsupported references and no post-R2004 visual/material/shadow state; all other fields are explicitly refused. It preserves signed zero in the Z coordinate stream and refuses negative zero in compressed thickness, scale or extrusion fields where the wire representation would normalize it. The guarded full-file encoder is unchanged.

The neutral r2004-line.json specifies a complete 42-byte frame. Independent JavaScript parsed the field bits, handle boundary and CRC, and its coordinate grammar was checked against local ODA section 20.4.21. A Rust regression compares exact bytes, reads the typed LINE through the R2004 reader, checks signed zero and rejects unsupported metadata. No native test has passed yet.

Completing AC1018 requires other entity and table/object families, the full version-aware Header and auxiliary semantic profile, mandatory section/container assembly and independent whole-file encode/reopen validation.
