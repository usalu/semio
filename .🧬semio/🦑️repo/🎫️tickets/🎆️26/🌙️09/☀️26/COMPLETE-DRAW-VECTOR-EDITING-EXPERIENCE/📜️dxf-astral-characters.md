# 📜️ DXF: characters above U+FFFF are written raw

`encode_characters` (stdio DXF, used by every file older than AC1021, so by draw's R12 export) escapes U+0080–U+FFFF as `\U+XXXX` and pushes characters above U+FFFF (emoji, mathematical letters) as raw UTF-8 bytes. Such a file is not UTF-8 by its version, so readers garble them.

Fix (`🧾️edits/dxf-astral-characters.json`): one escape per UTF-16 unit, and `decode_characters` joins a surrogate pair. 
## Source of the convention
- LibreDWG, [`src/bits.c`](https://github.com/LibreDWG/libredwg/blob/master/src/bits.c): `bit_utf8_to_TV` writes a supplementary character as `\U+%04X\U+%04X` (high and low UTF-16 surrogate), and `bit_u_expand` joins such a pair when reading. Read on 2026-12-24.
- ezdxf differs, [`lldxf/encoding.py`](https://github.com/mozman/ezdxf/blob/master/src/ezdxf/lldxf/encoding.py): its writer emits `\U+` with 8 hex digits above U+FFFF, its decoder reads only 4, so it does not round-trip its own form and would read a pair as two lone surrogates.
- No ODA text on surrogates was found. AutoCAD itself is not verified.

Test: `drawing_cad_layer_names_arrive_character_for_character_over_single_unit_turns` requires an all-ASCII DXF and fails on its emoji until this list is applied.

DWG is not affected: AC1024 stores strings as UTF-16.
