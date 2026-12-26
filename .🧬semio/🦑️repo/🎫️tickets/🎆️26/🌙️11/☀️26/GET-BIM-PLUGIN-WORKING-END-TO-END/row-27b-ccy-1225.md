# Row 27b: COBie 2.4 sheet and column names against an authoritative source

## Result

- The 19 sheet names and the column names of the 18 data sheets agree with BS 1192-4:2014, Annex A (UK code of practice for COBie).
- One column order differs (`Assembly`); `PickLists` is confirmed only in part.
- **No file in `ccy-r27b` was changed.** No cargo, no git, no file downloaded.
- **Not reached:** the NIBS / US COBie 2.4 template and NBIMS-US V3 4.2 Annex A. Nothing below is a confirmation by the US source.

## Source read

**[BS]** BS 1192-4:2014, read as a web page: <https://www.slideshare.net/slideshow/bsi-bs-119242014/76115453>

- It is the text of the British Standard, hosted by a third party (not by BSI), so the copy's integrity is not certified.
- It was read through the page reader, which summarises with a small model; it was not read by eye. The column lists were read in two separate passes and agreed.
- Annex A gives each sheet as an example table with one field per row. The order of the rows is taken as the column order.
- The printed table headers of Spare, Job, Impact, Document and PickLists repeat another sheet's name; their names come from the section headings A.13, A.15, A.16, A.17 and A.21.
- The code's columns, the fixture and these lists were compared by script (Rust `SHEETS` equals the fixture on all 19).

## Per sheet

| Sheet | Confirmed by [BS] |
|---|---|
| Contact | yes, names and order |
| Facility | yes, names and order (`External*` here) |
| Floor | yes, names and order |
| Space | yes, names and order |
| Zone | yes, names and order |
| Type | yes, names and order |
| Component | yes, names and order |
| System | yes, names and order |
| Assembly | names yes; **order no**: [BS] has `AssemblyType` 4th (after `CreatedOn`), the code has it 7th (after `ChildNames`) |
| Connection | yes, names and order |
| Spare | yes, names and order |
| Resource | yes, names and order |
| Job | yes, names and order |
| Impact | yes, names and order (`ImpactUnit` confirmed) |
| Document | yes, names and order |
| Attribute | yes, names and order |
| Coordinate | yes, names and order of the 15 columns; [BS] adds `RelativeTo`, `LRM` in its linear-referencing (infrastructure) example only |
| Issue | yes, names and order |
| PickLists | **partly**: 48 of 54 columns, in the same relative order, including the lower-case `obj*`. Not in [BS]: `ApprovalBy`, `Category-Facility`, `Category-Space`, `Category-Element`, `Category-Product`, `Category-Role` |

Sheet order equals the order of Annex A.

## Why nothing was corrected

- **Assembly order:** a secondary page, [UK checker documentation](https://thechecker.io/guidance/cobie-checker-implementation/) (not authoritative), says the UK 2025 template puts `AssemblyType` in column D and NBIMS-US V3 Annex A in column G. The code follows the US position. The sheet is header only. If the UK layout is wanted, move `AssemblyType` after `CreatedOn` in Rust `SHEETS` and in `📒️cobie/🔣️.json`; the Python oracle reads the fixture.
- **PickLists:** where [BS] has five classification columns named by UK tables (`Uniclass Table D 1998`, `Uniclass Table D and F 1998`, `Uniclass G and H or RICS SFCA 1998`, `Uniclass L 1998`, `Uniclass C 1998`) and `CIC Plan Of Works 2012`, the code has the five `Category-*` columns. These are national classification lists; the `Category-*` names and `ApprovalBy` stay unverified (they come from xBIM, per the row 27 report).

## Still open

- Compare with the US template or NBIMS-US V3 4.2 Annex A: [NIBS PDF](https://nibs.org/wp-content/uploads/2025/04/NBIMS-US_V3_4.2_COBie_Annex_A.pdf), found by search, not opened (opening a PDF saves a copy, and no download was allowed).
- The same secondary page says NBIMS-US V3 spells the system columns with the `External` prefix, the UK template `External` or `Ext`. [BS] has `Ext*` everywhere except Facility, as the code does. Whether the US Annex A differs is unverified.
- [BS] has an `Instruction` sheet (A.2), which the exporter does not write. The row 27 report calls it optional; that was not confirmed.

## Sources not reached

| Source | Outcome |
|---|---|
| <https://nibs.org/nbims/v3/cobie/> | HTTP 403; not retried |
| <http://www.buildingsmart-tech.org/mvd/IFC4Add2TC1/COBie/2.4/html/schema/views/cobie/> | TLS handshake failure; over plain HTTP, 409 |
| <http://docs.buildingsmartalliance.org/MVD_COBIE/schema/views/construction-operations/design-coordinated.htm> | host does not resolve |
| <https://www.wbdg.org/resources/construction-operations-building-information-exchange-cobie> | page came back with a title only |

No `blocker_report` was filed for these failed reads, because this task allowed writing only the clone and this report.
