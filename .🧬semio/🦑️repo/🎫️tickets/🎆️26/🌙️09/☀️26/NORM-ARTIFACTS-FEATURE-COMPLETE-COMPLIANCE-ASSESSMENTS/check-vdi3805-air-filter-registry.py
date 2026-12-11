from pathlib import Path
import csv
import sqlite3
import subprocess
import sys

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
source = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🦀️.rs'
rows = list(csv.DictReader((ticket / 'vdi3805-air-filter-registry.tsv').open(encoding='utf-8'), delimiter='\t'))
entries = source.read_text(encoding='utf-8').split('pub const CORRECTION_OVERLAYS: &[CorrectionOverlay] = &[', 1)[1].split('\n];', 1)[0]
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
rust = generated / 'vdi-air-filter-registry.rs'
binary = generated / ('vdi-air-filter-registry.exe' if sys.platform == 'win32' else 'vdi-air-filter-registry')
rust.write_text('''
#![allow(dead_code)]
struct SheetId(u16);
struct EditionId(u16, u8);
impl EditionId { const fn new(year: u16, month: u8) -> Self { Self(year, month) } }
struct CorrectionOverlay { id: &'static str, sheet: SheetId, base_edition: EditionId, effective: EditionId, summary_de: &'static str, summary_en: &'static str }
const OVERLAYS: &[CorrectionOverlay] = &[
''' + entries + '''
];
fn main() { for entry in OVERLAYS { println!("{}\\t{}\\t{:04}{:02}\\t{:04}{:02}", entry.sheet.0, entry.id, entry.base_edition.0, entry.base_edition.1, entry.effective.0, entry.effective.1); } }
''', encoding='utf-8')
try:
    subprocess.run(['rustc', '--edition=2021', str(rust), '-o', str(binary)], check=True)
    output = subprocess.check_output([str(binary)], text=True).splitlines()
    with sqlite3.connect(':memory:') as db:
        db.execute('CREATE TABLE overlays (sheet INTEGER, id TEXT, base TEXT, effective TEXT)')
        db.executemany('INSERT INTO overlays VALUES (?, ?, ?, ?)', (line.split('\t') for line in output))
        for row in rows:
            actual = db.execute('SELECT EXISTS(SELECT 1 FROM overlays WHERE sheet = ? AND id = ?)', (row['sheet'], row['id'])).fetchone()[0]
            assert actual == int(row['present']), row
            if actual:
                dates = db.execute('SELECT base, effective FROM overlays WHERE sheet = ? AND id = ?', (row['sheet'], row['id'])).fetchone()
                assert dates == (row['base'], row['effective']), (row, dates)
        print(f'{len(rows)} registry witnesses matched Rust and SQLite')
finally:
    rust.unlink(missing_ok=True)
    binary.unlink(missing_ok=True)
