import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Parser from "web-tree-sitter";

const folder = import.meta.dir, root = folder + "/🗑️generated";
const sha = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const reviewBytes = await Bun.file(root + "/bim-release-review-r02.json").bytes();
const review = JSON.parse(new TextDecoder().decode(reviewBytes));

async function productSource(suffix: string) {
    const matches = review.changes.filter(row => row.path.endsWith(suffix));
    expect(matches).toHaveLength(1);
    const source = await Bun.file(root + "/sheet-objects/" + matches[0].after).text();
    expect(sha(source)).toBe(matches[0].after);
    return source;
}

test("Viewer roster derives from its publication table and Editor publishes one lane set for every tool", async () => {
    expect(sha(reviewBytes)).toBe("37c66a369c5b9adf5b2ccca7e09ba26ac19dc7896041f433d70adb985c2075a3");
    const viewer = await productSource("👁️viewer/🦀️.rs");
    expect(sha(viewer)).toBe("7340889062f605496fb846a739e497a2e5086969e87a96cee3db74468af71538");
    const editor = await productSource("✏️editor/🦀️.rs");
    const start = editor.indexOf("macro_rules! bim_command_table");
    const end = editor.indexOf("macro_rules! command_enum", start);
    const rows = [...editor.slice(start, end).matchAll(/^\s*"([^"]+)" as "[^"]+" => \w+::\w+, \[([^\]]+)\];/gm)];
    const prior = await Bun.file(folder + "/bim-viewer-publication-contract-review.json").json();
    const repaired = await Bun.file(root + "/sheet-objects/" + prior.changes[0].after).text();
    const parseLanes = (source: string) => [...source.matchAll(/ArtifactToolPublicationContract \{ tool_id: ([A-Z_]+), lanes: &\[([a-zA-Z0-9_:, ]+)\] \}/g)]
        .map(([, id, lanes]) => ({ id, lanes: lanes.split(",").map(x => x.trim()) }));
    const current = parseLanes(viewer);
    expect(current).toEqual(parseLanes(repaired));
    expect(current.every(row => row.lanes.length === 1 && row.lanes[0] === "ArtifactToolPublicationLane::WindowConfig")).toBe(true);
    expect(viewer).toContain("ids[index] = VIEW_PUBLICATION_CONTRACTS[index].tool_id;");
    expect(viewer).toContain("const PUBLICATION_CONTRACTS: &'static [ArtifactToolPublicationContract] = VIEW_PUBLICATION_CONTRACTS;");
    expect(editor).toContain("pub const BIM_TOOL_IDS: &[&str] = &[$($id),+];");
    expect(editor).toContain("tool_id: $id, lanes: &[$(ArtifactToolPublicationLane::$lane),+]");
    const db = new Database(":memory:");
    try {
        db.run("CREATE TABLE tools (role TEXT, id TEXT, lane_count INTEGER CHECK(lane_count > 0), PRIMARY KEY(role,id))");
        for (const [, id, lanes] of rows) db.run("INSERT INTO tools VALUES ('editor', ?, ?)", [id, lanes.split(",").length]);
        for (const row of current) db.run("INSERT INTO tools VALUES ('viewer', ?, ?)", [row.id, row.lanes.length]);
        expect(rows.length).toBeGreaterThan(100);
        expect(db.query("SELECT COUNT(*) AS n FROM tools WHERE role = 'viewer'").get()).toEqual({ n: 10 });
        expect(db.query("SELECT COUNT(*) AS n FROM tools WHERE role = 'editor' AND id IN ('exportModel','exportSheets','prepareSectionOutline')").get()).toEqual({ n: 3 });
    } finally { db.close(); }
});

test("curved crop fixture constructors cover the exact frozen linework schema", async () => {
    const stage = await Bun.file(root + "/am/05/stage.json").json();
    const entries = Object.entries(stage.objects).filter(([path]) => path.endsWith("🗺️plan-linework/🦀️.rs"));
    expect(entries).toHaveLength(1);
    const [, pin] = entries[0];
    const schema = await Bun.file(root + "/am/05/objects/" + pin).text();
    expect(sha(schema)).toBe(pin);
    const fixture = await productSource("🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    const schemaTree = parser.parse(schema);
    const testTree = parser.parse(fixture);
    const scope = testTree.rootNode.namedChildren.find(node => node.type === "function_item" &&
        node.childForFieldName("name")?.text === "crop_keeps_the_extent_of_curved_paths_and_regions");
    expect(scope).toBeDefined();
    for (const name of ["PlanLinework", "PlanRegion", "PlanPolyline", "PlanVertex"]) {
        const definition = schemaTree.rootNode.namedChildren.find(node => node.type === "struct_item" && node.childForFieldName("name")?.text === name);
        const required = definition?.childForFieldName("body")?.namedChildren
            .filter(node => node.type === "field_declaration").map(node => node.childForFieldName("name")?.text).sort();
        const uses = scope!.descendantsOfType("struct_expression").filter(node => node.childForFieldName("name")?.text === name);
        expect(uses, name).toHaveLength(1);
        const provided = uses[0].childForFieldName("body")?.namedChildren.flatMap(node => {
            if (node.type === "field_initializer") return [node.childForFieldName("name")?.text];
            if (node.type === "shorthand_field_initializer") return [node.text];
            return [];
        }).sort();
        expect(required?.length, name).toBeGreaterThan(0);
        expect(provided, name).toEqual(required);
    }
    schemaTree.delete();
    testTree.delete();
    parser.delete();
});

test("the worktree Viewer also derives its tool roster without changing its eight contracts", async () => {
    const bytes = await Bun.file(folder + "/bim-viewer-single-roster-shared-review.json").bytes();
    expect(sha(bytes)).toBe("85e80704eed87cd64443896a6f8c1ab9a7e7b26dc3e48f97da23c9b34678a332");
    const [row] = JSON.parse(new TextDecoder().decode(bytes)).changes;
    const source = await Bun.file(root + "/sheet-objects/" + row.after).text();
    expect(sha(source)).toBe("5b50d148fef1951a64db882fb622b867d70f2bc777b5f4bf090623853cebc286");
    expect((source.match(/tool_id: [A-Z_]+, lanes: &\[ArtifactToolPublicationLane::WindowConfig\]/g) ?? []).length).toBe(8);
    expect(source).toContain("ids[index] = VIEW_PUBLICATION_CONTRACTS[index].tool_id;");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    const tree = parser.parse(source);
    expect(tree.rootNode.hasError()).toBe(false);
    tree.delete();
    parser.delete();
});
