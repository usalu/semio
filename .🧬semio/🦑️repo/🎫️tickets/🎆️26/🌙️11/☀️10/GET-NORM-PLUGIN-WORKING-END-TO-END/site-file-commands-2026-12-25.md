# Download, export and import commands on the old site (2026-12-25)

Every command clicked once per norm in the published build (127.0.0.1:8800), headless Chrome. Repeat it with `round.files([norm])` from `site-round-recheck.js`.

| Norm | File > Export Document | File > Import Document (the file just exported) | Editor takes an edit afterwards |
| --- | --- | --- | --- |
| din4108 | `.semio-archive`, 3035 bytes | edit is back after import | yes |
| din16798 | `.semio-archive`, 1880 bytes | edit is back after import | yes |
| din18599 | `.semio-archive`, 4253 bytes | edit is back after import | yes |
| en1990 | `.semio-archive`, 2338 bytes | edit is back after import | yes |
| en1991 | `.semio-archive`, 3203 bytes | edit is back after import | yes |
| en1992 | `.semio-archive`, 3904 bytes | edit is back after import | yes |
| en1993 | `.semio-archive`, 5131 bytes | accepted, carried edit not checked (no editable field in the opening view) | yes |
| en1994 | `.semio-archive`, 4160 bytes | edit is back after import | yes |
| en1995 | `.semio-archive`, 2680 bytes | edit is back after import | yes |
| en1996 | `.semio-archive`, 2296 bytes | edit is back after import | yes |
| en1997 | `.semio-archive`, 3783 bytes | edit is back after import | yes |
| en1998 | `.semio-archive`, 3167 bytes | edit is back after import | yes |
| en1999 | `.semio-archive`, 3361 bytes | edit is back after import | yes |
| iso16757 | `.semio-archive`, 3473 bytes | edit is back after import | yes |
| vdi3805 | `.semio-archive`, 3137 bytes | edit is back after import | yes |

The import dialog accepts `.semio-archive` only. The export is the binary document pack (header `SEM`, `norm.<id>.pack v1`).

## ISO 16757 only

Example `IFC box` (the other examples offer only the catalogue download).

| Command | File | Editor afterwards | Result |
| --- | --- | --- | --- |
| Download IFC catalogue | `catalogue.ifc`, 1057 bytes, `ISO-10303-21` | alive | pass |
| Download IFC geometry (tab Product) | `geometry.ifc`, 671 bytes, `ISO-10303-21` | alive | pass |
| Download STEP geometry (tab Product) | none | dead: `actor-poll.terminal`, every window shows Reload | **FAIL** |

Console of the failure:

```
[actor] original-turn.semantic InvariantViolated: box session requires its original source and recipient
undeclared refusal actor.poll.failed: original-turn.native-return-refused: semantic: InvariantViolated: box session requires its original source and recipient
input #4 setField refused: dispatch-failed (user window=norm-iso16757-geometry) — actor-poll.terminal
```

## What the site does not offer

No menu entry, window row or command in any of the 15 norms offers SQLite, CSV, JSON, XLSX or PDF. The Actions list has Copy and Paste of entities (clipboard, not a file).
