import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import Parser from "web-tree-sitter";
import vectors from "./bim-sheet-crop-index.vectors.json";

const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "bim-sheet-crop-index-patch");
const prior = ["0203983ae7d16fe3e4b2e24331deb72eb26e31a8a2379a6e716bc742c45b61b0", "7df493da33692ea3ed3e4173cc04c6acd9cc06242f7f4ac546ee5142d9614230", "bffb41a77baef789124d3f8e6686bcdf51d00b4c963215c9821054d45112adf5"];
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

test("Sheet inference builds one crop index per shared source scale and preserves source order", async () => {
    const source = await Promise.all(prior.map(id => readFile(join(generated, "sheet-objects", id), "utf8")));
    const metadata = await readFile(join(stage, "patch-stage.json"));
    expect(hash(metadata)).toBe("3540a817bedd98b302d0dc545b099bb6293f826a7bdf408ea7c0b2f27895246d");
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
    const [compute, drawing, filters] = patched;
    expect(compute).toContain("crop_indexes.entry(source_scale)");
    expect(compute).toContain("crop_counts.get(&source_scale)");
    expect(compute).toContain("drop(crop_indexes)");
    expect(drawing).toContain("self.at_with_scale(scale).1");
    expect(filters).toContain("SpatialGrid::build");
    expect(filters).toContain("matches.sort_unstable()");
});

test("independent crop vectors preserve touching primitives and order in each source scale", () => {
    using database = new Database(":memory:");
    const overlap = database.query("select json_extract(value,'$.id') as id from json_each(?1) where json_extract(value,'$.scale')=?2 and json_extract(value,'$.x0')<=?5 and json_extract(value,'$.x1')>=?3 and json_extract(value,'$.y0')<=?6 and json_extract(value,'$.y1')>=?4 order by key");
    for (const crop of vectors.crops) {
        const found = overlap.all(JSON.stringify(vectors.shapes), crop.scale, ...crop.bounds) as { id: string }[];
        expect(found.map(row => row.id), crop.name).toEqual(crop.expected);
    }
});
