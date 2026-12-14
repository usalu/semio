import { stagePayload } from "./bim-stage-payload.ts";
import Parser from "web-tree-sitter";
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join, resolve} from "node:path";

await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(resolve("node_modules", "tree-sitter-wasms", "out", "tree-sitter-rust.wasm")));
type Location = {line: number; qualified: string};
type Collision = {method: string; firstLine: number; secondLine: number};
function conditional(node: Parser.SyntaxNode): boolean {
    for (let cursor = node.previousNamedSibling; cursor?.type === "attribute_item"; cursor = cursor.previousNamedSibling) {
        if (/^#\[\s*(cfg|cfg_attr)\b/.test(cursor.text)) return true;
    }
    return false;
}
function audit(source: string): Collision[] {
    const tree = parser.parse(source);
    if (!tree || tree.rootNode.hasError()) throw Error("Rust syntax failed before method audit");
    try {
        const occurrences = new Map<string, Location>();
        const collisions: Collision[] = [];
        const visit = (node: Parser.SyntaxNode, module: string) => {
            if (node.type === "mod_item") module += "::" + node.childForFieldName("name")?.text;
            if (node.type === "impl_item") {
                if (conditional(node) || node.childForFieldName("trait")) return;
                const target = node.childForFieldName("type")?.text.replace(/\s+/g, "");
                const block = node.childForFieldName("body");
                if (!target || !block) throw Error("Rust impl tree changed");
                for (const method of block.namedChildren) {
                    if (method.type !== "function_item" || conditional(method)) continue;
                    const name = method.childForFieldName("name")?.text;
                    if (!name) throw Error("Rust method tree changed");
                    const qualified = (module ? module + "::" : "") + target + "::" + name;
                    const line = method.startPosition.row + 1;
                    const prior = occurrences.get(qualified);
                    if (prior) collisions.push({method: qualified, firstLine: prior.line, secondLine: line});
                    else occurrences.set(qualified, {line, qualified});
                }
                return;
            }
            if (node.type === "source_file" || node.type === "mod_item" || node.type === "declaration_list") {
                for (const child of node.namedChildren) visit(child, module);
            }
        };
        visit(tree.rootNode, "");
        return collisions;
    } finally {
        tree.delete();
    }
}

assert.equal(audit("struct A; impl A { fn f(&self) {} } impl A { fn f(&self) {} }")[0]?.method, "A::f");
assert.deepEqual(audit("struct A; trait T { fn f(&self); } impl T for A { fn f(&self) {} } impl A { fn f(&self) {} }"), []);
assert.deepEqual(audit("struct A; impl A { #[cfg(unix)] fn f(&self) {} #[cfg(windows)] fn f(&self) {} }"), []);
const [stage, pin] = Bun.argv.slice(2);
if (!stage || !pin || !/^[a-z][a-z0-9-]*$/.test(stage) || !/^[a-f0-9]{64}$/.test(pin)) throw Error("Expected exact stage and SHA-256");
const dir = join(import.meta.dir, "🗑️generated", stage);
const sha = (body: Buffer) => createHash("sha256").update(body).digest("hex");
const manifest = readFileSync(join(dir, "inventory.json"));
assert.equal(sha(manifest), pin);
const files: [string, string, string, string][] = JSON.parse(manifest.toString());
let count = 0, failures = 0;
for (const [path, , expected] of files) {
    if (!path.endsWith(".rs")) continue;
    const body = readFileSync(stagePayload(dir, path, expected));
    assert.equal(sha(body), expected, path);
    count++;
    for (const collision of audit(body.toString())) {
        failures++;
        console.log(JSON.stringify({path, ...collision}));
    }
}
console.log(JSON.stringify({stage, auditedRustFiles: count, unconditionalCollisions: failures}));
if (failures) process.exitCode = 1;
