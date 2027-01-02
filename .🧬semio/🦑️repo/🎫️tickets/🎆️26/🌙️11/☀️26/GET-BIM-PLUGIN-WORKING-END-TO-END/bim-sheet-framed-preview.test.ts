import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import Parser from "web-tree-sitter";
import vectors from "./bim-sheet-framed-preview.vectors.json";

const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "bim-sheet-framed-preview-patch");
const base = "7d9cbf037cdf63f94fdb3565643780afb44dfb88dcbdc7778854d11736973f1c";
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

test("ordinary Sheet crops are prepared at inference and selected by exact frame during Arrange", async () => {
    const baseBytes = await readFile(join(generated, "bim-release-review-r09-ifc-" + base.slice(0, 20) + ".json"));
    expect(hash(baseBytes)).toBe(base);
    const review = JSON.parse(baseBytes.toString("utf8")).changes;
    const model = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
    const frozenBytes = await readFile(join(generated, "bim-candidate-source-1625.json"));
    expect(hash(frozenBytes)).toBe("94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
    const frozen = JSON.parse(frozenBytes.toString("utf8")).root;
    const metadataBytes = await readFile(join(stage, "patch-stage.json"));
    expect(hash(metadataBytes)).toBe("e84d6ef42c2170422b22a1d21809b9e24f50a7d1bc773406a27b6e8db23304f7");
    const input = async (path: string) => {
        const name = model + path;
        const row = review.find((item: { path: string }) => item.path === name);
        return readFile(row ? join(generated, "sheet-objects", row.after) : join(frozen, name), "utf8");
    };
    let inference = await input("🧬️schema/💡️inferences/🕸️model-graph/🧮️compute/🦀️.rs");
    let drawing = await input("🧬️schema/💡️inferences/🖼️view-linework/🦀️.rs");
    let gesture = await input("✏️editor/🧵️gestures/🖼️viewports/🦀️.rs");
    const metadata = JSON.parse(metadataBytes.toString("utf8"));
    expect(metadata.baseReviewSha256).toBe(base);
    const patchBytes = await readFile(join(stage, "input.patch"));
    expect(hash(patchBytes)).toBe(metadata.patchSha256);
    const patches = parsePatch(patchBytes.toString("utf8"));
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const [index, row] of metadata.files.entries()) {
        const source = await input(row.path.slice(model.length));
        expect(hash(source)).toBe(row.pre);
        const next = applyPatch(source, patches[index]!, { fuzzFactor: 0 });
        expect(typeof next).toBe("string");
        const text = next as string;
        expect(hash(text)).toBe(row.post);
        const tree = parser.parse(text);
        expect(tree?.rootNode.hasError(), row.path).toBe(false);
        tree?.delete();
        if (row.path.endsWith("🕸️model-graph/🧮️compute/🦀️.rs")) inference = text;
        if (row.path.endsWith("🖼️view-linework/🦀️.rs")) drawing = text;
        if (row.path.endsWith("🧵️gestures/🖼️viewports/🦀️.rs")) gesture = text;
    }
    parser.delete();
    const compose = inference.split("let framed: Vec<ScaledLines>")[1]!.split("drawing.rescaled.extend")[0]!;
    expect(compose).toContain("prepare_crop");
    expect(compose).not.toContain("legends::shows(&drawn) && viewport.draws(id)");
    expect(drawing).toContain('("print_frames",');
    expect(drawing).toContain("row.crop.as_ref() == Some(crop)");
    expect(gesture).toContain("drawing.preview_for_crop(&placed.viewport, placed.scale, crop)");
    expect(gesture).not.toContain("drawing.printed(&placed.viewport, placed.scale)");
});

test("independent crop vectors keep exact same-frame variants and reject stale pending geometry", () => {
    using database = new Database(":memory:");
    const pick = database.query("select json_extract(value, '$.drawing') as name from json_each(?1) where json_extract(value, '$.viewport') = ?2 and json_extract(value, '$.crop') = json(?4) order by (json_extract(value, '$.scale') = ?3) desc, key limit 1");
    for (const row of vectors.cases) {
        const found = pick.get(JSON.stringify(vectors.drawings), row.viewport, row.scale, JSON.stringify(row.crop)) as { name: string } | null;
        expect(found?.name ?? null, row.name).toBe(row.expected);
    }
    const geometry = database.query("with recursive ids(i) as (select 0 union all select i+1 from ids where i < ?1), paths(x,id) as (select case when i=?1 then 5 else -5 end,i from ids) select id from paths where x between 0 and 10 order by id limit 256");
    expect(geometry.all(vectors.offFramePrefix)).toEqual([{id:vectors.offFramePrefix}]);
});
