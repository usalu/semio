# Text layout reconstruction

The referenced layout module, its TypeScript peer and the preview corpus were missing in both live source and protected 320b capture. The current HEAD predates these exports. Existing drawing, SVG and SQLite consumers require preview catalog families and separate source metadata preserving arbitrary family strings, number-or-expression sizes and six-number affine values.

The shared schema and TypeScript peer are being authored by the parent. An isolated Rust preview core now exists in `📝️text/🧬️layout/📐️core.rs`, with the four catalog families, affine array codec and validated preview layout. It is not mounted: source metadata and its DSL/canonical/retirement ownership remain necessary. No Rust build or test has run.
