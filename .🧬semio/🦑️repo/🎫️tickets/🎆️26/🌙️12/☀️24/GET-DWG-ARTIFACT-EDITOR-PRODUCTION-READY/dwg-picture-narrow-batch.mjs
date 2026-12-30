
import { createHash } from "node:crypto";
import assert from "node:assert/strict";
import Parser from "web-tree-sitter";
const root="\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5c4}\uFE0Fstdio/\u{1f5ff}\uFE0Fartifacts/\u{1f58a}\uFE0Fdwg/\u{1f3c5}\uFE0Fstandards/\u{1f51f}ac1024/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u{1f441}\uFE0Fviewer/\u{1f5bc}\uFE0Fcanvas/\u{1f5fa}\uFE0Fpicture/";
const prod=root+"\u{1f980}\uFE0F.rs", test=root+"\u{1f9ea}\uFE0Ftests/\u{1f980}\uFE0F.rs", fixture=root+"\u{1f9ea}\uFE0Ftests/\u{1f9eb}\uFE0Ffixtures/picture-transitions.csv";
const source=await Bun.file(prod).text(), oldTests=await Bun.file(test).text();
const sha=s=>createHash("sha256").update(s).digest("hex");
assert.equal(sha(source),"1068a0d007f8862181e89ffaa3c6baec93edc67a7965c611738a859ba61dce0b");
assert.equal(sha(oldTests),"4432db3330e590d3bfdd4d720b90abbc4a2ba2d28e05189de6d16e4696b661c6");
assert(!(await Bun.file(fixture).exists()));
const entries=[
 ["    painted: u64,\n}","    painted: u64,\n    #[cfg(test)]\n    order_scans: usize,\n}"],
 ["        let before: Vec<u64> = self.groups.iter().map(|group| group.first).collect();","        let regroup = fresh || !styled || build.is_none() || self.build != build;\n        let before: Option<Vec<u64>> = (!fresh && regroup).then(|| {\n            #[cfg(test)]\n            { self.order_scans += self.groups.len(); }\n            self.groups.iter().map(|group| group.first).collect()\n        });"],
 ["        if fresh || !styled || build.is_none() || self.build != build {","        if regroup {"],
 ["        if !fresh && self.groups.len() == before.len() && self.groups.iter().zip(&before).all(|(group, first)| group.first == *first) {","        if !fresh && before.as_ref().is_none_or(|before| self.groups.len() == before.len() && self.groups.iter().zip(before).all(|(group, first)| group.first == *first)) {"]
];
let candidate=source;for(const [a,b] of entries){assert.equal(candidate.split(a).length,2,"guard " + a);candidate=candidate.replace(a,b)}
assert(candidate.includes("return self.manifest.patch(heads);"));
const native=await Bun.file(new URL("dwg-picture-native-tests.held.rs",import.meta.url)).text();
const neutral=await Bun.file(new URL("dwg-picture-neutral-test.held.rs",import.meta.url)).text();
const tests=oldTests+"\n"+native+"\n"+neutral;
const csv=await Bun.file(new URL("dwg-picture-transitions.csv",import.meta.url)).text();
await Parser.init();const parser=new Parser();parser.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
assert(!parser.parse(candidate).rootNode.hasError(),"runtime Rust syntax");assert(!parser.parse(tests).rootNode.hasError(),"test Rust syntax");
assert.equal(csv.trim().split("\n").length-1,10);
if(process.argv.includes("--apply")){
 assert.equal(await Bun.file(prod).text(),source);assert.equal(await Bun.file(test).text(),oldTests);assert(!(await Bun.file(fixture).exists()));
 await Bun.write(fixture,csv);await Bun.write(test,tests);await Bun.write(prod,candidate);
}
console.log(JSON.stringify({applied:process.argv.includes("--apply"),runtime:sha(candidate),tests:sha(tests),fixture:sha(csv),cases:10}));
