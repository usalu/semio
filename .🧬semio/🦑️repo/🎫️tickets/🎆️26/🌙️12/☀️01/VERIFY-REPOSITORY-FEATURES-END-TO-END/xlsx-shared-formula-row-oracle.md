# XLSX Shared Formula Row Oracle

With independently installed openpyxl 3.1.5 `Translator` and origin `B2`, destination `C3` (row and column offsets +1):

| Formula | Translator result |
|---|---|
| `=SUM(1:1)` | `=SUM(2:2)` |
| `=SUM($1:$2)` | `=SUM($1:$2)` |
| `=SUM(1:$2)` | `=SUM(2:$2)` |
| `=SUM($1:2)` | `=SUM($1:3)` |
| `=SUM('Sales 2025'!1:2)` | `=SUM('Sales 2025'!2:3)` |
| `=SUM('[Book.xlsx]Sheet 1'!1:$2)` | `=SUM('[Book.xlsx]Sheet 1'!2:$2)` |
| `=SUM([Book.xlsx]Sheet1!1:2)` | `=SUM([Book.xlsx]Sheet1!2:3)` |
| `=SUM([Book1]Sheet1!1:2)` | `=SUM([Book1]Sheet1!2:3)` |
| `=1+1.5+"1:2"` | unchanged |

Current `base/🧬️schema/🧮️calculation/📋️shared-formula/🦀️.rs:23-52,105-107` scans references only from letters or `$`, and requires a column part before a row; bare row ranges are not translated. A row-range parser needs to distinguish colon-bound row references from ordinary numeric/scientific literals and quoted text, preserve independent `$` anchors and qualifiers, and use the repository's grid limit policy.

The scanner also examines text inside unquoted brackets as formula tokens. For `[Book1]Sheet1!1:2`, it interprets `Book1` as a cell-like candidate; the four-letter column fails `shifted_column`, so it emits `#REF!` inside the workbook qualifier. `[A1]` likewise looks movable. Protect external workbook qualifiers as lexical units before reference matching; test both bracketed and quoted forms alongside normal references and structured references.

The independent reader is a useful differential oracle, not proof of Excel behavior at grid limits: openpyxl returns row 1048577 when shifting 1048576 down and raises `TranslatorError` for row 1 moved above the grid. The repository currently documents `#REF!` for out-of-grid references; verify the exact desired row-range error shape independently rather than adopting those openpyxl boundary outcomes. No product code or build was run. Openpyxl and its cache were installed under ticket `🗑️generated` because managed repo ingress was temporarily unable to load a concurrently missing source module; the parent explicitly authorized native Python for this fallback.

The production scanner now translates row-only ranges, keeps bracketed external workbook names and structured table references intact, and preserves both endpoints of unquoted or mixed-quoted 3D sheet qualifiers. The same shared row helper applies the XLSX grid limits and independent absolute anchors to cell and row-range references. The neutral fixture incorporates openpyxl outputs for all cases. With the new fixture, the live Rust translator demonstrated seven failures before the row/bracket fix and three failures before the 3D qualifier fix. The final isolated production run passed all 26 oracle cases and the registered grid limits. The currently admitted native snapshot predates this scanner change, so the registered model test and fresh browser target still need current builds.
