import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import Parser from "web-tree-sitter";

const root = import.meta.dirname;
const objectDir = join(root, "🗑️generated", "sheet-objects");
const review = JSON.parse(readFileSync(join(root, "bim-outline-addressable-ids-review.json"), "utf8"));
const fixtures = JSON.parse(readFileSync(join(objectDir, review.changes[1].after), "utf8")) as [string, string, number, boolean][];

test("addressability vectors agree with actual JSON escaping of action identifiers", () => {
    for (const [name, token, count, accepted] of fixtures) {
        const value = token.repeat(count);
        const wire = JSON.stringify(value).replace(/[\u0080-\uffff]/g, character =>
            "\\u" + character.charCodeAt(0).toString(16).padStart(4, "0"));
        const encodedCost = wire.slice(1, -1).replace(/\\(.)/g, "$1").length;
        expect({ name, accepted: value.length > 0 && encodedCost <= 4096 }).toEqual({ name, accepted });
    }
});

test("action-addressable source and its native regression are exact", async () => {
    const bytes = readFileSync(join(root, "bim-outline-addressable-ids-review.json"));
    expect(Bun.SHA256.hash(bytes, "hex")).toBe("ef772c0c414f89ae72cacac5c06ff1f4b9b64336ab9a686d71bbb953a5f481af");
    const source = readFileSync(join(objectDir, review.changes[0].after));
    expect(Bun.SHA256.hash(source, "hex")).toBe(review.changes[0].after);
    await Parser.init();
    const parser = new Parser();
    parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
    expect(parser.parse(source.toString()).rootNode.hasError()).toBe(false);
});
