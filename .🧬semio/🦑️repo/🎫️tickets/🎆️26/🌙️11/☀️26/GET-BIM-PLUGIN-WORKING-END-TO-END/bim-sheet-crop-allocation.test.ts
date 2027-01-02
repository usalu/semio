import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, parsePatch } from "diff";
import { Database } from "bun:sqlite";
import { Vector2 } from "three";
import Parser from "web-tree-sitter";
import vectors from "./bim-sheet-crop-allocation.vectors.json";

const generated = join(import.meta.dirname, "🗑️generated");
const stage = join(generated, "bim-sheet-crop-allocation-patch");
const before = ["6014a69200c4bc6b29c8382583382867af917380aa6667c37abe08881a3a9b58", "017276e64d6c58e316be0667e0046f0587b24ea821f1f189fe5d751a3ebaa04c"];
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");

test("Sheet crop rejects off-frame primitives before flattening and copies only emitted geometry", async () => {
    const source = await Promise.all(before.map(id => readFile(join(generated, "sheet-objects", id), "utf8")));
    const metadataBytes = await readFile(join(stage, "patch-stage.json"));
    expect(hash(metadataBytes)).toBe("f338106c2c8d6b4528e675b33fe2d932755cb37c307c8c7edd6f733d782e3b5c");
    const metadata = JSON.parse(metadataBytes.toString("utf8"));
    const patchBytes = await readFile(join(stage, "input.patch"));
    expect(hash(patchBytes)).toBe(metadata.patchSha256);
    expect(metadata.files.map((file: { pre: string }) => file.pre)).toEqual(before);
    const patches = parsePatch(patchBytes.toString("utf8"));
    const patched = source.map((text, index) => {
        expect(hash(text)).toBe(before[index]);
        const next = applyPatch(text, patches[index]!, { fuzzFactor: 0 });
        expect(typeof next).toBe("string");
        expect(hash(next as string)).toBe(metadata.files[index].post);
        return next as string;
    });
    const [plan, filters] = patched;
    const body = plan!.split("pub fn clipped(")[1]!.split("//#endregion")[0]!;
    expect(body).not.toContain("..plan.clone()");
    expect(body).not.toContain("..line.clone()");
    expect(body).not.toContain("..region.clone()");
    expect(body).toContain("path_touches_crop(&region.outer");
    expect(body).toContain("path_touches_crop(&line.vertices");
    expect(body.indexOf("path_touches_crop(&region.outer")).toBeLessThan(body.indexOf("let outer = ring_in"));
    expect(body.indexOf("path_touches_crop(&line.vertices")).toBeLessThan(body.indexOf("for span in flat"));
    expect(filters).toContain("pub(crate) fn path_touches_crop");
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    for (const text of patched) {
        const tree = parser.parse(text);
        expect(tree?.rootNode.hasError()).toBe(false);
        tree?.delete();
    }
    parser.delete();
});

test("independent crop vectors keep intersecting segment bounds and skip remote geometry", () => {
    using database = new Database(":memory:");
    const overlap = database.query("select max(?1,?3)>=?5 and min(?1,?3)<=?7 and max(?2,?4)>=?6 and min(?2,?4)<=?8 as keep");
    for (const vector of vectors.paths) {
        const [from, to] = vector.endpoints.map(point => new Vector2(...point as [number, number]));
        const samples = vector.bulge === 0 ? [from!, to!] : Array.from({length: 65}, (_, index) => {
            const middle = from!.clone().lerp(to!, 0.5);
            return from!.clone().rotateAround(middle, Math.PI * Math.sign(vector.bulge) * index / 64);
        });
        const low = samples.reduce((point, next) => point.min(next), from!.clone());
        const high = samples.reduce((point, next) => point.max(next), from!.clone());
        const row = overlap.get(low.x, low.y, high.x, high.y, ...vector.crop) as { keep: number };
        expect(Boolean(row.keep), vector.name).toBe(vector.keep);
    }
});
