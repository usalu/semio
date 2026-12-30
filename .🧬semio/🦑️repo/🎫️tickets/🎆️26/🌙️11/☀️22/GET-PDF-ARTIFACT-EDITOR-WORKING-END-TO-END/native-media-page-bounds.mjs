import fs from "node:fs";
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";
import { spawnSync } from "node:child_process";

const root = new URL(".", import.meta.url);
const script = fs.readFileSync(new URL("native-media-bounds-anchors.mjs", root), "utf8");
const file = JSON.parse(script.match(/const file = (".*");/)[1]);
const edits = JSON.parse(script.match(/const changes = ([\s\S]*?);\nlet source/)[1]);
let source = fs.readFileSync(file, "utf8");
for (const [before, after] of edits) {
    if (source.includes(after)) continue;
    assert.equal(source.split(before).length,2,before);
    source = source.replace(before,after);
}
const begin = source.indexOf("fn complete_media_export_page(");
const end = source.indexOf("\n///", begin);
assert.ok(begin >= 0 && end > begin);
const method = source.slice(begin,end);
const cases = JSON.parse(fs.readFileSync(file.replace(/[^/]+$/, "media-export-page-cases.json"), "utf8"));
const db = new DatabaseSync(":memory:");
const query = db.prepare("SELECT CASE WHEN ?3 > 4096 THEN 'page-too-large' WHEN ?3 = 0 AND ?4 = 0 THEN 'empty-page' WHEN ?2 + ?3 > ?1 THEN 'overrun' WHEN ?4 = 1 AND ?2 + ?3 <> ?1 THEN 'incomplete' ELSE 'ok' END AS outcome");
const rows = cases.map(c => {
    assert.equal(query.get(c.total,c.received,c.page,Number(c.terminal)).outcome,c.expect);
    return "(" + [c.total,c.received,c.page,c.terminal,JSON.stringify(c.expect)].join(",") + ")";
});
const rust = [
    "type ProgramFault = String;",
    "mod semio_plugin { pub struct ArtifactOutputChunks; impl ArtifactOutputChunks { pub const CHUNK_BYTES: usize = 4096; } }",
    method,
    "fn main() {",
    "  for (total,received,page,terminal,expect) in [" + rows.join(",") + "] {",
    "    let mut bytes = vec![3;received];",
    "    let chunk = vec![7;page];",
    "    let prior = bytes.clone();",
    "    let outcome = complete_media_export_page(&mut bytes,total,&chunk,terminal);",
    "    match outcome {",
    "      Ok(is_terminal) => { assert_eq!(expect,\"ok\"); assert_eq!(is_terminal,terminal); assert_eq!(&bytes[..received],prior); assert_eq!(&bytes[received..],chunk); }",
    "      Err(fault) => { assert_eq!(fault,format!(\"media-export.{expect}\")); assert_eq!(bytes,prior); }",
    "    }",
    "  }",
    "  println!(\"{} native media page cases passed\", " + rows.length + ");",
    "}",
].join("\n");
const output = decodeURIComponent(new URL("🗑️generated/native-media-page-bounds",root).pathname);
const build = spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2024","-o",output,"-"],{input:rust,encoding:"utf8"});
if (build.status !== 0) throw Error(build.stderr || build.error);
const checked = spawnSync(output,[],{encoding:"utf8"});
if (checked.status !== 0) throw Error(checked.stderr || checked.error);
console.log(checked.stdout.trim());
