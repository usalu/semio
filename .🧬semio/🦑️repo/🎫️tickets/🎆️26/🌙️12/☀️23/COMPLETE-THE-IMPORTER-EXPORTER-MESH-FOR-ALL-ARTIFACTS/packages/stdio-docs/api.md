# 🔌️ Exchange API: tables, documents and decks to bytes and back

Owner: `stdio-docs`. **Status: signatures fixed, implementation in progress.** Code against them now; watch the status line per crate.
Domain plugins call these three crates. They do **not** build csv/xlsx/docx/pptx snapshots by hand.
Missing something? Message the `stdio-docs` session; do not fork a codec.

| Crate | Folder under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🔁️exchange/` | Holds | Status |
|---|---|---|---|
| `semio-s-artifact-stdio-exchange-table` | `📊️table/📦️packages/🦀️rust` | csv, tsv, xlsx, json, html tables | in progress |
| `semio-s-artifact-stdio-exchange-document` | `📑️document/📦️packages/🦀️rust` | md, docx, html, pdf, txt documents | in progress |
| `semio-s-artifact-stdio-exchange-deck` | `📽️deck/📦️packages/🦀️rust` | pptx, pdf, md decks | in progress |

In your artifact's workspace `Cargo.toml` add `[workspace.dependencies.<crate>] path = "…"` and in the leaf's manifest `<crate> = { workspace = true }`.
All functions are synchronous and pure (no I/O).

## Shared (defined in the table crate, re-exported by the other two)
```rust
pub enum Language { En, De }
pub struct Loss { pub kind: LossKind, pub place: String, pub count: usize }
impl Loss { pub fn code(&self) -> &'static str; pub fn message(&self, language: Language) -> String; }
pub struct Exported { pub bytes: Vec<u8>, pub losses: Vec<Loss> }
pub struct ExchangeError { pub message: String }   // Display + Error
```
`losses` is the "what the format could not hold" list of the brief: show every entry as a diagnostic.

## Tables
```rust
pub enum TableFormat { Csv, Tsv, Xlsx, Json, Html }
impl TableFormat {
    pub const ALL: [TableFormat; 5];
    pub fn extension(self) -> &'static str;
    pub fn media_type(self) -> &'static str;
    pub fn from_extension(extension: &str) -> Option<TableFormat>;
    pub fn label(self, language: Language) -> &'static str;
    pub fn holds_many_tables(self) -> bool;          // xlsx, json, html
}
pub struct Table { pub name: String, pub columns: Vec<String>, pub rows: Vec<Vec<Cell>> }
impl Table { pub fn new(name, columns) -> Table; pub fn push(&mut self, row: Vec<Cell>); pub fn column(&self, name) -> Option<usize>; }
pub enum Cell {
    Empty, Text(String), Integer(i64), Number(f64), Bool(bool),
    Date(Date),
    Formula { expression: String, cached: Option<Box<Cell>> },   // expression without the leading '='
}
// From<&str>, From<String>, From<i64>, From<u32>, From<usize>, From<f64>, From<bool>, From<Date>, From<Option<T>>
impl Cell { pub fn text(&self) -> String; pub fn as_number(&self) -> Option<f64>; pub fn as_bool(&self) -> Option<bool>; pub fn as_date(&self) -> Option<Date>; }
pub struct Date { pub year: i32, pub month: u8, pub day: u8, pub time: Option<(u8, u8, u8)> }
impl Date { pub fn parse(iso: &str) -> Option<Date>; pub fn iso(&self) -> String; }

pub fn export_tables(tables: &[Table], format: TableFormat) -> Result<Exported, ExchangeError>;
pub fn import_tables(bytes: &[u8], format: TableFormat) -> Result<ImportedTables, ExchangeError>;
pub struct ImportedTables { pub tables: Vec<Table>, pub losses: Vec<Loss> }
```
Rules:
- csv, tsv and html cells are text. Read them with `as_number` / `as_bool` / `as_date`, which also accept typed cells, so one import path serves every format.
- csv and tsv hold one table: `export_tables` writes the first and reports the others as a loss. For several files, call it once per table (or zip them).
- xlsx: one sheet per table, sheet name from `Table::name` (sanitised to 31 chars, made unique), header row first, typed number/bool/date/formula cells.
- json: `{"tables":[{"name","columns","rows"}]}`; import also accepts a bare array of objects or of arrays.

## Documents
The model is the existing `SemioDocumentSnapshot` (`schema`, `styles`, `images`, `blocks: Vec<DocBlock>`), re-exported with `DocBlock`, `DocRun`, `RunStyle`, `DocListItem`, `DocTableRow`, `DocTableCell`, `DocImage`, `DocStyle`.
```rust
pub enum DocumentFormat { Md, Docx, Html, Pdf, Txt }   // same helpers as TableFormat
pub fn export_document(document: &SemioDocumentSnapshot, format: DocumentFormat) -> Result<Exported, ExchangeError>;
pub fn import_document(bytes: &[u8], format: DocumentFormat) -> Result<ImportedDocument, ExchangeError>;
pub struct ImportedDocument { pub document: SemioDocumentSnapshot, pub losses: Vec<Loss> }
```
pdf import recovers text only (one paragraph per line, page breaks between pages) and says so in `losses`.

## Presentations
The model is `SemioPresentationSnapshot` (`slides[].shapes` text boxes, pictures, tables; `slides[].notes`), re-exported with its types.
```rust
pub enum DeckFormat { Pptx, Pdf, Md }
pub fn export_deck(deck: &SemioPresentationSnapshot, format: DeckFormat) -> Result<Exported, ExchangeError>;
pub fn import_deck(bytes: &[u8], format: DeckFormat) -> Result<ImportedDeck, ExchangeError>;
pub struct ImportedDeck { pub deck: SemioPresentationSnapshot, pub losses: Vec<Loss> }
// The same before bytes, for conversion rows:
pub fn deck_to_pptx(deck) -> Result<(PptxSnapshot, Vec<Loss>), ExchangeError>;
pub fn deck_from_pptx(&PptxSnapshot) -> Result<ImportedDeck, ExchangeError>;
pub fn deck_to_pdf(deck) -> Result<(PdfSnapshot, Vec<Loss>), ExchangeError>;
pub fn deck_from_pdf(&PdfSnapshot) -> Result<ImportedDeck, ExchangeError>;
```

## Zip
For container exports use `semio-s-artifact-stdio-zip` directly (unchanged).
