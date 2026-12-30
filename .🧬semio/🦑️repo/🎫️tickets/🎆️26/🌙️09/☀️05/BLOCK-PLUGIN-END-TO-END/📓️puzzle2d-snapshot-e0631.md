# Puzzle2D snapshot E0631

Puzzle release `20261230T030206540Z-68593-8opn2b` failed in `🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs:21`: `Option::map_or` needed a function accepting `&PagedUtf8`, while the `Cell::PagedText` constructor has `&dyn Utf8Text` as its argument. Live source still contained the failing form. A closure now supplies the coercion at the call site while preserving the original borrowed paged text and null representation.

The existing neutral snapshot fixture contains a present empty string, a present Unicode string including NUL, and absent optional fields. A new Rust SQLite projection/restore regression checks these cases; a new independent TypeScript/Bun SQLite query and restore test passed `20261230T050218911Z-37203-uyozea` (5 expectations). The existing wider independent SQLite test passed `20261230T050202847Z-32786-jhz6oh`. Neither test compiles the changed Rust; the added Rust regression and release compiler need a later managed run. No full build was started.
