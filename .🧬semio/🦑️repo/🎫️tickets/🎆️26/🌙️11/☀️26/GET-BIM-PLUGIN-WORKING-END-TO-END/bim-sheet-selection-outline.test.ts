import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import Parser from "web-tree-sitter";
import vectors from "./bim-sheet-selection-outline.vectors.json";

const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "bim-sheet-selection-outline-patch");
const prior = ["c1972696bf197246be8ec6f94a87b4a9b783dccaaa2a7d201efdde47c7e072f5", "e742a746b85851598e8c5cb5f507c0fbdad28a484d9185d2dbe844ac9449989b"];
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

test("Sheet publishes the exact independently pageable viewport outline through its normal canvas route", async () => {
    const source = await Promise.all(prior.map(id => readFile(join(generated, "sheet-objects", id), "utf8")));
    const metadata = await readFile(join(stage, "patch-stage.json"));
    expect(hash(metadata)).toBe("c47ff656eb2fe3b6eba0856fadaec3f23943bf909ea8eeb84556024a8d7e97ea");
    const manifest = JSON.parse(metadata.toString("utf8"));
    const bytes = await readFile(join(stage, "input.patch"));
    expect(hash(bytes)).toBe(manifest.patchSha256);
    const patches = parsePatch(bytes.toString("utf8"));
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    const patched = source.map((text, index) => {
        expect(hash(text)).toBe(manifest.files[index].pre);
        const next = applyPatch(text, patches[index]!, { fuzzFactor: 0 });
        expect(typeof next).toBe("string");
        const code = next as string;
        expect(hash(code)).toBe(manifest.files[index].post);
        const tree = parser.parse(code);
        expect(tree?.rootNode.hasError()).toBe(false);
        tree?.delete();
        return code;
    });
    parser.delete();
    const [app, underlays] = patched;
    const sheet = app!.split("let artwork = ||")[1]!.split("or_else(|_| undrawn(labels))")[0]!;
    expect(sheet).toContain("OutlineIndex::of(snapshot");
    expect(sheet).toContain("layout.viewports.iter()");
    expect(sheet).toContain("let (artwork, index) = match operation");
    expect(sheet).toContain("outline_anchor(sheet::SURFACE_ID");
    expect(sheet).toContain("cursor.outline_offset(&anchor), outline_selected");
    const route = underlays!.split("pub fn sheet_window(")[1]!.split("\n}\n")[0]!;
    expect(route).toContain("scene.selection_outline_json = outline");
    expect(route).toContain("publish(instance, view_state, sheet::BODY_KEY, sheet::SURFACE_ID, scene");
});

test("Sheet outline rows agree with independent scoped pagination and selection vectors", () => {
    using database = new Database(":memory:");
    const query = database.query("select json_extract(value,'$.id') as id, json_extract(value,'$.id') in (select value from json_each(?2)) as selected from json_each(?1) where json_extract(value,'$.sheet')=?3 order by id limit ?4 offset ?5");
    for (const fixture of vectors.cases) {
        const result = query.all(JSON.stringify(vectors.viewports), JSON.stringify(fixture.selection), fixture.sheet, fixture.limit, fixture.offset) as { id:string; selected:number }[];
        expect(result.map(row => ({ id:row.id,selected:Boolean(row.selected) })), fixture.name).toEqual(fixture.expected);
    }
});
