# 🧾️ DWG codec lane report (2026-12-24)

**Verification state: none of the code below has been type-checked or tested.** Builds were refused by the host or never got the shared build lock; the codec lane's queued check was stopped on the coordinator's instruction, who now runs one combined check (`run-all.log` in the scratchpad). The round trip of `architectural.dwg` is unverified.

## Written
| Step | Change |
|---|---|
| 1 Opaque preservation | `DwgEntityBody::Opaque` and `DwgLogicalObjectBody::Opaque` keep the class-specific data, string and handle bits (`📥️import/📦️objects/🫙️opaque`); writer in `📤️export/🧱️records/📐️entities/➕️extended`. Entities keep editable common data and proxy graphics. `dwg_notices` and `decode_dwg_with_notices` give typed notices. |
| 2 New entities | MTEXT, HATCH, SOLID, TRACE, POLYLINE_2D, VERTEX_2D, ATTRIB, ATTDEF, all dimensions, LEADER, RAY, XLINE, MINSERT: read, write, JSON schema, proto, graphql, ts, SQLite (canonical JSON document table). MLEADER, WIPEOUT, IMAGE, TOLERANCE, 3DSOLID, REGION, BODY stay opaque. |
| 3 Robustness | AC1027/AC1032 take the full object path; unreadable header/summary/… sections fall back to defaults with a notice; damaged records are preserved or dropped with a notice; constant header profile checks no longer refuse a file; file-declared allocation sizes capped; the geometry projection skips bad entities. |
| AC1015 geometry | New: section locator (`locate_r2000_sections`), layout `DwgObjectLayout::R2000` (no xdictionary bit, sibling links, bare colour index, LAYER), polyline vertices linked by owner; `AC1015` added to the acadrust read oracle. **Never compiled.** |
| Writer fixes | True colour and transparency are written (was a save error); an owner handle above the entity handle is written (was a save error); a BLOCK without a header no longer blocks saving. |
| 4 Tests | `📤️export/🧪️tests/➕️extended` with the neutral fixture `🧫️fixtures/➕️extended/🔣️.json`, `acadrust` as oracle in both directions, damaged-input fuzz. **Never run.** |

Model names for the other lanes: `codec-model.md`.

## Not done
- AC1015 dimension and other version-specific entity fields are unverified; TEXT/LAYER rely on the oracle test once it runs.
- Compile and test `semio-s-artifact-stdio-dwg-write` (coordinator). `Cargo.lock` may need a refresh for the new path dependencies.
- **Older-version parity is not done.** AC1015, AC1018 and AC1021 read geometry and layers only (no tables, blocks, layouts, dictionaries or header). Closing this needs version branches in every table/style/block/associativity decoder (all assume R2007+ string streams and R2010 framing), plus header variants; the writer must also not re-emit older-version opaque bits.
- AC1032 ATTRIB, ATTDEF and MTEXT carry R2018 fields that are not decoded; they are preserved as opaque.
- A preserved object from an AC1027/AC1032 file is written with R2010 framing; classes whose layout changed in R2013+ keep their newer bits.
- Older-version classes and header: R2013 header differences beyond `REQUIREDVERSIONS` and one handle are unverified.
- Typed entities drop their proxy graphic on save.
- No LibreDWG or ezdxf oracle: neither is installed.
- The SQLite TypeScript reader does not reconstruct the two new document tables; SQLite body fixtures have no `opaque` example.
- `codec-generate-entities.py` generated the model and schema surfaces once; it is not a build step.

## Older-version parity (2026-12-24, second pass; supersedes "Older-version parity is not done")

Edited in the copy `/private/tmp/dwg-codec-work`; **not compiled, not run**.

| Version | Loaded through the AC1024 decoders | Not loaded (notice with `not_loaded`) |
|---|---|---|
| AC1018 | header, classes, summary, dependencies, template, revisions; table controls; block, layer, style, linetype, appid, dimstyle, vport records; dictionaries, xrecords, dictionary variables, layouts, multiline styles, sort tables, scales, placeholders; all typed entities incl. INSERT, BLOCK, VIEWPORT | TABLESTYLE, MLEADERSTYLE, MATERIAL, VISUALSTYLE, dynamic-block and associativity objects with strings, VIEW, UCS, GROUP, opaque entities, text-dash linetypes, block preview pictures |
| AC1021 | as AC1018; the string-stream decoders (styles, dynamic blocks, associativity) also run and succeed where the record layout equals AC1024 | every record a strict decoder rejects, VIEW, UCS, GROUP, block preview pictures |
| AC1015 | as AC1018 (no summary or dependencies, they do not exist); owned entities, vertices and attributes linked by owner | as AC1018; non-empty plot view names |

- Guard: `dwg_refuses_overwrite(&notices)` over `decode_dwg_with_notices`. Also set for a failed object read (geometry-only fallback), a failed Classes/Header/SummaryInfo/FileDepList/Template section, damaged records, and code pages other than ASCII, Latin-1, UTF-8 and Windows 874/1250-1258 (before AC1021).
- **Open, editor lane:** `✏️editor/🦀️.rs` calls `decode_dwg`, which drops the notices; it must call `decode_dwg_with_notices` and refuse to save over the original when the guard holds. The notices for dropped records are not in the snapshot.
- Real AutoCAD files of these versions usually carry TABLESTYLE and similar, so expect the guard to hold for many of them.
- Behaviour also changed for AC1024+: the handle-stream terminal fill value is no longer checked (length still is).
- Unverified against files: header, classes and per-record field order come from ODA 5.4.1; no real AC1015/1018/1021 file is in the repository; `acadrust` is the only oracle.

## 🔎️ Review findings pass (2026-12-24, in `/private/tmp/dwg-next`)

**Not type-checked, not tested.** All changed `.rs` files parse with `rustfmt`. This section supersedes "preserved or dropped" for damaged records and "keeps newer bits" for AC1027/AC1032.

| # | Verdict | Change |
|---|---|---|
| 1 Foreign bits | Fixed for AC1027/AC1032 (AC1015–1021 already dropped them) | Bits are preserved only from AC1024 records with a valid CRC; every other undecoded record gets a `not_loaded` notice |
| 2 Reader bounds | Fixed | `read_ms` and handles over 8 bytes return errors; also header sentinel offset, preview size product, R2007 page size and declared section size |
| 3 Save panics | Panic claim wrong: each cited index/unwrap sat behind a guard that returned an error. Refusals fixed | All writers write every reactor and the missing-dictionary flag (`write_object_relations`); state guards removed in writers and decoders. A real panic (non-ASCII checksum string) fixed |
| 4 Dangling handles | Fixed by nulling/removing, not stubs (`📥️import/📦️objects/🧹️prune`) | Required styles/layers move to a remaining one; INSERT, polyline, sub-entities, layout and sort table that need a lost record are dropped with a notice; header relations nulled |
| 5 Silent changes | Null reactors (and null XRECORD references), damaged-CRC rewrite, INSERT/MINSERT flag+SEQEND, negative VERTEX_2D width (now refused): fixed | Dropped on purpose and documented in the writer: unnamed dimension flag bits, the unnamed bit before the flip arrows, LEADER box height/width. **Wrong:** both flip-arrow bits and null hatch boundary handles were already kept |
| 6 EED, 70/71 | Fixed | Over-long EED/XRECORD/TU lengths and table counts are errors; 70/71 get a notice (`not_loaded` false, no meaning after AC1015) |
| 7 Own review | Fixed | SummaryInfo/AppInfo/dependency/preview stored sections refused to save beyond fixed capacity (SummaryInfo: 128 bytes, so also every not-loaded record); true colour with RGB 0 read a handle never written; ownerless explicit-owner entity refused; dictionary strings over 32767 bits refused; `ACDBDICTIONARYWDFLT` without default |

Tests: `📤️export/🧪️tests/🛡️hostile` with fixture `🧫️fixtures/🛡️hostile/🔣️.json`; the AC1027/AC1032 case in `➕️extended` updated. New dev-dependency `dwg-read-objects` on the write crate (`Cargo.lock` needs a refresh).

Open:
- Handles inside preserved bit streams and inside dynamic-block/associativity graphs are not pruned.
- Real AC1027/AC1032 files will now often hold `not_loaded` objects (custom classes), so saving over them is refused.
- Header: per-version field order is unverified against real files, and the reader sets several policy fields to constants instead of keeping them.
- Table, style and block codecs were reviewed for reader/writer symmetry only, not against ODA byte layouts.
