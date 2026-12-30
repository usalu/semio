/** 🧪️ Generates the standalone Rust harness from the shared worksheet-title vectors. */
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import vectors from "./worksheet-title-vectors.json";

const workspace = resolve(import.meta.dir, "../../../../../../..");
const source = join(workspace, "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/worksheet-title.rs");
const output = join(import.meta.dir, "🗑️generated");
const rows = vectors.map(({ name, valid }) => `        (${JSON.stringify(name)}, ${valid}),`).join("\n");

await mkdir(output, { recursive: true });
await writeFile(join(output, "worksheet-title-harness.rs"), `#[path = ${JSON.stringify(source)}]
mod title;

use title::{WorksheetTitleCursor, WorksheetTitleStep};

#[test]
fn vectors() {
    for (name, valid) in [
${rows}
    ] {
        let mut cursor = WorksheetTitleCursor::default();
        assert_eq!(cursor.advance(name, 0), (0, WorksheetTitleStep::Pending));
        let mut consumed = 0;
        loop {
            let (used, state) = cursor.advance(name, 1);
            consumed += used;
            if state != WorksheetTitleStep::Pending {
                assert_eq!(state == WorksheetTitleStep::Valid, valid, "{name:?}");
                break;
            }
            assert!(used > 0 && consumed <= name.chars().count() + 1);
        }

        let mut cursor = WorksheetTitleCursor::default();
        assert_eq!(cursor.advance(name, usize::MAX).1 == WorksheetTitleStep::Valid, valid, "{name:?}");
    }
}
`);
