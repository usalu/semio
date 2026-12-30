
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import Decimal from "decimal.js";
import Parser from "web-tree-sitter";
const root = new URL("./", import.meta.url);
const path = "\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5c4}\uFE0Fstdio/\u{1f5ff}\uFE0Fartifacts/\u{1f58a}\uFE0Fdwg/\u{1f3c5}\uFE0Fstandards/\u{1f51f}ac1024/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u{1f441}\uFE0Fviewer/\u{1f5bc}\uFE0Fcanvas/\u{1f5fa}\uFE0Fpicture/\u{1f980}\uFE0F.rs";
const source = await Bun.file(path).text();
const oldBefore = "        let before: Vec<u64> = self.groups.iter().map(|group| group.first).collect();";
const newBefore = "        let regroup = fresh || !styled || build.is_none() || self.build != build;\n        let before: Option<Vec<u64>> = regroup.then(|| self.groups.iter().map(|group| group.first).collect());";
const oldBranch = "        if fresh || !styled || build.is_none() || self.build != build {";
const newBranch = "        if regroup {";
const oldCheck = "        if !fresh && self.groups.len() == before.len() && self.groups.iter().zip(&before).all(|(group, first)| group.first == *first) {";
const newCheck = "        if !fresh && before.as_ref().is_none_or(|before| self.groups.len() == before.len() && self.groups.iter().zip(before).all(|(group, first)| group.first == *first)) {";
let candidate = source;
for (const [before, after] of [[oldBefore,newBefore],[oldBranch,newBranch],[oldCheck,newCheck]]) {
  assert.equal(candidate.split(before).length, 2, "source guard failed: " + before);
  candidate = candidate.replace(before, after);
}
assert(!source.includes(newBefore), "red structural predicate already present");
assert(candidate.includes("return self.manifest.patch(heads);"));
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
assert(!parser.parse(candidate).rootNode.hasError(), "candidate Rust syntax");
const cases = await Bun.file(new URL("dwg-picture-transitions.json", root)).json();
for (const c of cases) {
  const regroup = c.fresh || !c.styled || !c.known || !c.same;
  const same = c.oldGroups.length === c.newGroups.length && c.oldGroups.every((v,i) => v === c.newGroups[i]);
  const original = !c.fresh && same ? "patch" : "rebuild";
  const revised = !c.fresh && (!regroup || same) ? "patch" : "rebuild";
  assert.equal(original,c.decision,c.name);
  assert.equal(revised,original,c.name);
  if (!regroup) assert(same,c.name);
}
Decimal.set({precision:60});
const multiplier = new Decimal("11400714819323198485"), modulus = new Decimal(2).pow(64), shift = new Decimal(2).pow(58);
let count=0;
for(let i=1;i<=4096;i++) {
  const independent = new Decimal(i).mul(multiplier).mod(modulus).dividedToIntegerBy(shift).isZero();
  const native = (BigInt.asUintN(64,BigInt(i)*0x9e3779b97f4a7c15n)>>58n)===0n;
  assert.equal(native,independent,"boundary "+i);
  if(native)count++;
}
console.log(JSON.stringify({sourceSha256:createHash("sha256").update(source).digest("hex"), candidateSha256:createHash("sha256").update(candidate).digest("hex"), red:"expected missing regroup", syntax:"tree-sitter passed", cases:cases.length, decimalBoundaryChecks:4096, groups:count, wroteRuntime:false}));
