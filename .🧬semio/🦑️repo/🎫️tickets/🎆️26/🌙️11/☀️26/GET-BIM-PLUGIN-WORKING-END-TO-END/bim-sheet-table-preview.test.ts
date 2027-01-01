import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const folder = import.meta.dir, root = folder + "/🗑️generated";
const fixture = await Bun.file(folder + "/bim-sheet-table-preview.cases.json").json();

test("moving the Sheet table window preserves its size and moves only the outline and label", () => {
    const db = new Database(":memory:");
    try {
        const query = db.query(`with shift(x,y,w,h) as (select ?1+?5, ?2+?6, ?3, ?4)
            select json_array(json_array(x,y), json_array(x+w,y), json_array(x+w,y+h), json_array(x,y+h)) as corners,
            json_array(x,y-1) as label from shift`);
        const result = query.get(...fixture.paperWindow, ...fixture.move);
        expect(JSON.parse(result.corners)).toEqual(fixture.corners);
        expect(JSON.parse(result.label)).toEqual(fixture.label);
    } finally { db.close(); }
});

test("Sheet table preview borrows the paper window without cloning or preparing its schedule rows", async () => {
    const reviews = [
        ["bim-sheet-table-preview-frozen-review.json", "78ed13ac3ab84d99cae5133bd78eadccb27e3a8787d9c325da6e342f4f1ba072"],
        ["bim-sheet-table-preview-shared-review.json", "09ff135e46e9dd715fc3be76cf240887d2096faf088b2b07ed3abb653dd7baa0"],
        ["bim-sheet-table-preview-native-test-review.json", "d82f9dc4f9be12cda89837746d0b687d650fdc4eb00e70020c18fb92489b62db"],
    ];
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const [file, pin] of reviews) {
        const manifest = await Bun.file(folder + "/" + file).bytes();
        expect(Bun.SHA256.hash(manifest, "hex")).toBe(pin);
        const { changes } = JSON.parse(new TextDecoder().decode(manifest));
        for (const row of changes) {
            const source = await Bun.file(root + "/sheet-objects/" + row.after).text();
            expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
            if (row.path.endsWith(".json")) {
                expect(JSON.parse(source)).toEqual(fixture);
                continue;
            }
            const tree = parser.parse(source);
            expect(tree.rootNode.hasError(), row.path).toBe(false);
            if (file.endsWith("native-test-review.json")) {
                expect(source).toContain('include_str!("schedule-preview.json")');
            } else {
                const start = source.indexOf("if row.table.is_some()");
                const end = source.indexOf("let Some(view)", start);
                const branch = source.slice(start, end);
                expect(branch).toContain(".map(|placed| placed.window)");
                expect(branch).toContain("return ghost(&window, label)");
                expect(branch).not.toContain(".clone()");
                expect(branch).not.toContain("place(");
            }
            tree.delete();
        }
    }
    parser.delete();
});
