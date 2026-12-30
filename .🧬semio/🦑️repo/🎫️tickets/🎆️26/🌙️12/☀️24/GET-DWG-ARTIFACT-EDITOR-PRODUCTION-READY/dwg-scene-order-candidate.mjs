
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import Parser from "web-tree-sitter";
const root="\u270F\uFE0Fs/\u{1f50c}\uFE0Fplugins/\u{1f5c4}\uFE0Fstdio/\u{1f5ff}\uFE0Fartifacts/\u{1f58a}\uFE0Fdwg/\u{1f3c5}\uFE0Fstandards/\u{1f51f}ac1024/\u{1fa86}\uFE0Fsubsets/\u2733\uFE0Fany/\u{1f441}\uFE0Fviewer/\u{1f5bc}\uFE0Fcanvas/";
const source=await Bun.file(root+"\u{1f980}\uFE0F.rs").text();
const helper=String.raw`fn can_increment_scene_order(before: &[semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject], after: &[semio_s_artifact_stdio_dwg_snapshot_objects::DwgLogicalObject]) -> bool {
    if before.len() == after.len() && before.iter().zip(after).all(|(a, b)| a.handle == b.handle) { return true; }
    let old: HashSet<u64> = before.iter().map(|object| object.handle).collect();
    let now: HashSet<u64> = after.iter().map(|object| object.handle).collect();
    let mut retained = before.iter().filter(|object| now.contains(&object.handle)).map(|object| object.handle);
    let (mut appended, mut last) = (false, None);
    for object in after {
        if old.contains(&object.handle) {
            if appended || retained.next() != Some(object.handle) { return false; }
        } else {
            if last.is_some_and(|handle| handle >= object.handle) { return false; }
            appended = true;
            last = Some(object.handle);
        }
    }
    retained.next().is_none()
}

`;
const replacements=[
 ["/// \u{1f3ac}\uFE0F The scene of ",helper+"/// \u{1f3ac}\uFE0F The scene of "],
 ["            let entry = entries.remove(at);\n            let changed = changed_handles(&entry.snapshot, snapshot);", "            let entry = entries.remove(at);\n            if !can_increment_scene_order(&entry.snapshot.drawing.objects, &snapshot.drawing.objects) { return None; }\n            let changed = changed_handles(&entry.snapshot, snapshot);"]
];
let candidate=source;
for(const [a,b] of replacements){assert.equal(candidate.split(a).length,2,"guard: "+a);candidate=candidate.replace(a,b)}
assert(!source.includes("can_increment_scene_order"),"red: live source already changed");
await Parser.init();const p=new Parser();p.setLanguage(await Parser.Language.load("node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm"));
assert(!p.parse(candidate).rootNode.hasError(),"candidate Rust parse");
const tests=await Bun.file(new URL("dwg-scene-order-native-tests.held.rs",import.meta.url)).text();assert(!p.parse(tests).rootNode.hasError(),"native regression Rust parse");
console.log(JSON.stringify({sourceSha256:createHash("sha256").update(source).digest("hex"),candidateSha256:createHash("sha256").update(candidate).digest("hex"),guards:2,sourceChanged:false}));

export {source,candidate};
