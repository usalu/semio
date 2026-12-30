# 🏷️ AC1018 registered application record

Added an isolated AC1018 APPID record encoder for a non-xref name, group 71 byte, nonzero APPID control owner, no EED, reactors, extension dictionary or unmodelled references. The profile explicitly rejects xrefs and text not representable in the supplied code page. It writes the inline name and old table flags before the group 71 byte, followed by the owner soft pointer and null xref hard pointer. The full-file guard remains intact.

The Open Design specification section 20.4.66 and LibreDWG's APPID specification both describe the name and common table flags, group 71 raw byte, and object handle stream. A neutral frame fixture contains `ACAD`, handle 0x12, owner 0x09 and nonzero group 71 value 125. A separate JavaScript bit parser verified the object type, identity, all fields, 117-bit handle boundary, handle codes, padding and CRC. The Rust regression compares the bytes, uses the existing R2004 reader and exercises xref and unrepresentable-text refusals. It also corrected the adjacent layer regression to use the start of the handle stream as the main-stream boundary.

A focused export-group native regression was enqueued; its result was pending when this report was written. No third-party binary parser or complete AC1018 file round trip has run.

Sources: [Open Design specification](https://static.opendesign.com/files/guestdownloads/OpenDesign_Specification_for_.dwg_files.pdf#page=176), [LibreDWG specification](https://github.com/LibreDWG/libredwg/blob/master/src/dwg.spec).
