# 🗃️ AC1018 simple table controls

Extended the isolated R2004 control encoder to VIEW, UCS, VPORT and APPID, with null owner, no EED, reactors, extension dictionary or unmodelled references, and ordered nonzero soft-owner entry handles. The existing generic R2004 object dispatcher reaches the new variants; full-file refusal remains intact.

Open Design specification sections 20.4.59, 20.4.61, 20.4.63 and 20.4.65 describe the control handle order. LibreDWG's independent `dwg.spec` gives the same entry-handle vector and no trailing special handles for these four types. VIEW uses BL in both the current reader and LibreDWG. UCS and VPORT use BS in the current reader and LibreDWG, with a BS-versus-BL uncertainty noted there; APPID uses BL in LibreDWG and the specification, but the current reader uses BS. The new UCS, VPORT and APPID profiles refuse counts above 255, where the BS and BL encodings can diverge. Test cases assert 255 accepted and 256 rejected.

Four neutral fixtures cover empty VIEW and UCS and single-entry VPORT and APPID. A separate JavaScript bit parser checked identity, declared bit boundary, count, null owner, ordered soft-owner entries, terminal padding and CRC for each. The Rust regression compares the fixtures with encoder output and decodes each with the existing R2004 reader. No native test or third-party binary parser has run in this slice.

Sources: [Open Design specification](https://static.opendesign.com/files/guestdownloads/OpenDesign_Specification_for_.dwg_files.pdf#page=167), [LibreDWG specification](https://github.com/LibreDWG/libredwg/blob/master/src/dwg.spec).
