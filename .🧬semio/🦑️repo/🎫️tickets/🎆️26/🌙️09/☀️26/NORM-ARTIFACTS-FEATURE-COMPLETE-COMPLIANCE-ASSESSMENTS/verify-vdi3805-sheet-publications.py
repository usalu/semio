import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile


root = Path(sys.argv[1])
fixture = root / "✏️editor/🧪️tests/🖐️handcrafted/🔣️.json"
vectors = json.loads(fixture.read_text(encoding="utf-8"))["sheetPublications"]
registry = (root / "🧬️schema/📸️snapshot/🗂️sheet-registry/🦀️.rs").read_text(encoding="utf-8")
registry = registry[registry.index("pub struct EditionId"):].replace(
    "pub struct EditionId", "#[derive(Clone, Copy, Debug, PartialEq)]\npub struct EditionId", 1
)
registry = re.sub(r"(?m)^#\[(?!derive)[^\n]+\n", "", registry)
registry = re.sub(r", value_derive::\w+", "", registry)
projection = (root / "🖐️handcrafted/🧮️projection/🦀️.rs").read_text(encoding="utf-8")
selector = (root / "🖐️handcrafted/🪟️windows/📚️sheets/🦀️.rs").read_text(encoding="utf-8")
projection = projection[projection.index("pub fn pick"):projection.index("//#endregion 🔖️Sheets")]
selector = selector[selector.index("fn count"):selector.index("fn summary")]
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix="vdi-publication-", dir=generated) as work:
    program = Path(work) / "probe.rs"
    binary = Path(work) / "probe.exe"
    program.write_text("""
        #![allow(dead_code)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct SheetId(pub u16);
        #[derive(Clone, Copy, PartialEq)]
        pub enum Locale { En, De }
        pub struct CatalogueProduct { sheet: SheetId, id: String }
        pub struct Catalogue { products: Vec<CatalogueProduct> }
        pub struct Vdi3805Snapshot { catalog: Catalogue }
        fn chrome<'a>(en: &'a str, de: &'a str, locale: Locale) -> &'a str {
            if locale == Locale::De { de } else { en }
        }
    """ + registry + projection + selector + """
        fn main() {
            let document = Vdi3805Snapshot { catalog: Catalogue { products: Vec::new() } };
            for (key, locale) in [("en", Locale::En), ("de", Locale::De)] {
                for row in sheet_rows(&document, locale) {
                    println!("{key}\t{}\t{}\t{}\t{}\t{}", row.id, row.status,
                        row.edition.as_deref().unwrap_or(""),
                        row.related_draft.as_deref().unwrap_or(""),
                        detail(&row, locale));
                }
            }
        }
    """, encoding="utf-8")
    subprocess.run([os.environ.get("NORM_WITNESS_RUSTC", "rustc"), "--edition=2024", "-o", binary, program], check=True)
    rows = (line.split("\t") for line in subprocess.check_output([binary.resolve()], text=True).splitlines())
    with sqlite3.connect(":memory:") as db:
        db.execute("create table publication (lang text, sheet integer, status text, edition text, draft text, detail text)")
        db.executemany("insert into publication values (?, ?, ?, nullif(?, ''), nullif(?, ''), ?)", rows)
        for expected in vectors:
            row = db.execute(
                "select status, edition, draft, detail from publication where lang=? and sheet=?",
                (expected["locale"], expected["sheet"]),
            ).fetchone()
            assert row[:3] == tuple(expected[key] for key in ("status", "edition", "draft")), expected
            assert ("edition" in row[3] or "Ausgabe" in row[3]) == bool(expected["edition"]), row
            assert ("Related draft" in row[3] or "Zugehöriger Entwurf" in row[3]) == bool(expected["draft"]), row
        assert db.execute(
            "select count(*) from publication where status in ('reserved', 'reserviert') and edition is not null"
        ).fetchone() == (0,)
    print(f"{len(vectors)} bilingual publication rows agree with the fixture through production Rust and SQLite")
