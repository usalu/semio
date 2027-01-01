import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const folder = import.meta.dir, root = folder + "/🗑️generated";
const fixture = await Bun.file(folder + "/bim-sheet-preview-printed.cases.json").json();

test("a prepared crop belongs to the exact viewport and the exact printed scale", () => {
    const db = new Database(":memory:");
    try {
        db.run("create table frames (scale integer, viewport text, label text not null)");
        const choose = db.query(`select label from frames
            where scale=?1 and (viewport=?2 or viewport is null)
            order by viewport is null limit 1`);
        for (const { scale, viewport, label } of fixture.rows) db.run("insert into frames values (?,?,?)", [scale, viewport, label]);
        for (const { scale, viewport, expected } of fixture.cases)
            expect(choose.get(scale, viewport)?.label ?? "default").toBe(expected);
    } finally { db.close(); }
});

test("Sheet preview consumes the exact prepared crop source in the reviewed Rust", async () => {
    const bytes = await Bun.file(folder + "/bim-sheet-printed-preview-review.json").bytes();
    expect(Bun.SHA256.hash(bytes, "hex")).toBe("dbf07eb390724606201aff84f70badbe15316c5dfad390a7ad001a74111625a9");
    const { changes } = JSON.parse(new TextDecoder().decode(bytes));
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const row of changes) {
        const source = await Bun.file(root + "/sheet-objects/" + row.after).text();
        expect(Bun.SHA256.hash(source, "hex")).toBe(row.after);
        if (row.path.endsWith(".json")) {
            expect(JSON.parse(source)).toEqual(fixture);
        } else {
            const tree = parser.parse(source);
            expect(tree.rootNode.hasError(), row.path).toBe(false);
            tree.delete();
        }
    }
    const drawing = await Bun.file(root + "/sheet-objects/" + changes[0].after).text();
    const preview = await Bun.file(root + "/sheet-objects/" + changes[1].after).text();
    expect(drawing).toContain("self.rescaled.iter().filter(|row| row.scale == scale)");
    expect(drawing).toContain("Some(id) if id == viewport => return &row.lines");
    expect(preview).toContain("drawing.printed(&placed.viewport, placed.scale)");
    parser.delete();
});
