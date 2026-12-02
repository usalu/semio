const { readFileSync } = require("node:fs");
const assert = require("node:assert/strict");
const { SaxesParser } = require("saxes");
const fixture = JSON.parse(readFileSync(__dirname + "/xlsx-revision-stable-handle-cases.json", "utf8"));
const parser = new SaxesParser();
const stack = []; let root;
parser.on("opentag", tag => { const node = { name: tag.name, attrs: Object.entries(tag.attributes), children: [] }; if (stack.length) stack[stack.length - 1].children.push(node); else root = node; stack.push(node); });
parser.on("text", text => stack[stack.length - 1].children.push(text));
parser.on("closetag", () => stack.pop());
parser.write(fixture.xml).close();
let hash = 0xcbf29ce484222325n;
function bytes(buf) { for (const byte of buf) hash = BigInt.asUintN(64, (hash ^ BigInt(byte)) * 0x100000001b3n); }
function length(n) { const b=Buffer.alloc(8); b.writeBigUInt64LE(BigInt(n)); bytes(b); }
function field(s) { const b=Buffer.from(s,"utf8"); length(b.length); bytes(b); }
function visit(node) { if (typeof node === "string") { field(node); return; } bytes(Buffer.from([0])); field(node.name); length(node.attrs.length); for (const [name,value] of node.attrs) { field(name); field(value); } length(node.children.length); for (const child of node.children) visit(child); }
visit(root);
assert.equal(hash.toString(16).padStart(16,"0"),fixture.revision);
console.log("Saxes canonical revision fixture matched");
