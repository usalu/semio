import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "zek-house-mounted-bcf");
const target = join(generated, "house-bcf-quoted-retirement-fixture");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
const inventory: [string, string, string, string][] = JSON.parse(verified(join(source, "inventory.json"), "75aa282986f358e29539deeb48c3303d2170a62bc755ba1e04d30b263eb89425"));
const [path, live, preimage] = inventory.find(([p]) => p.includes("/🏙️bim/") && p.endsWith("/📤️export-model/🧪️tests/🔬️unit/🦀️.rs")) ?? [];
if (!path || !live || !preimage || existsSync(target)) throw Error("Cannot stage exact House fixture");
verified(path, live);
const original = verified(join(source, "tree", path), preimage);
const open = "                let mut document_caller = OriginalJobFixtureCaller::admit(";
const close = "                document_caller.retire(CLOSE_STOCK);";
if (original.split(open).length !== 2 || original.split(close).length !== 2) throw Error("Changed test anchors");
const start = original.indexOf(open);
const end = original.indexOf(close) + close.length;
let block = original.slice(start, end);
function replace(expected: string, successor: string) {
    if (block.split(expected).length !== 2) throw Error("Changed test anchor " + expected);
    block = block.replace(expected, () => successor);
}
replace("                for _ in 0..5_000_000 {", [
    "                for _ in 0..turn_limit.unwrap_or(5_000_000) {",
].join("\n"));
const successStart = block.indexOf("                assert!(sealed);");
const successEnd = block.indexOf("                for _ in 0..(1 << 18) {", successStart);
if (successStart < 0 || successEnd < 0) throw Error("Changed retirement setup");
block = block.slice(0, successStart) + [
    "                if turn_limit.is_some() {",
    "                    assert!(!sealed);",
    "                    document_caller.cancel().cancel().await;",
    "                    assert!(document_caller.turn(CLOSE_GRANT, |cx| Ok(document.as_mut().unwrap().advance(&graph, read, cx))).unwrap().is_err());",
    "                } else {",
    "                    assert!(sealed);",
    "                    assert!(document_caller.turn(CLOSE_GRANT, |cx| Ok(document.as_mut().unwrap().take(&mut queue, read, cx))).unwrap().unwrap());",
    "                    let output = queue.as_ref().unwrap();",
    "                    let mut bytes = Vec::new();",
    "                    while let Some(chunk) = output.take_chunk().unwrap() { bytes.extend_from_slice(&chunk); }",
    "                    assert_eq!(bytes, archive);",
    "                }",
    "                let first = document.as_ref().unwrap().close_demand(CLOSE_GRANT.maximum_copy_bytes).unwrap();",
    "                let denied = RetainedCloneGrant { maximum_copy_bytes: first.copy_bytes - 1, ..CLOSE_GRANT };",
    "                assert!(!document_caller.retirement_turn(denied, |cx| Ok(OriginalBcfDocumentArchive::close_slot(&mut document, &graph, read, cx))).unwrap().unwrap());",
    "                assert_eq!(document.as_ref().unwrap().close_demand(CLOSE_GRANT.maximum_copy_bytes).unwrap().copy_bytes, first.copy_bytes);",
].join("\n") + "\n" + block.slice(successEnd);
replace("                    document_caller.retirement_turn(CLOSE_GRANT, |cx| Ok(OriginalBcfDocumentArchive::close_slot(&mut document, &graph, read, cx))).unwrap().unwrap();",
    [
        "                    let demand = document.as_ref().unwrap().close_demand(CLOSE_GRANT.maximum_copy_bytes).unwrap();",
        "                    let grant = RetainedCloneGrant {",
        "                        maximum_copy_bytes: demand.copy_bytes,",
        "                        maximum_capacity_bytes: demand.capacity_bytes,",
        "                        maximum_release_bytes: demand.release_bytes,",
        "                        maximum_depth: demand.depth,",
        "                        ..CLOSE_GRANT",
        "                    };",
        "                    document_caller.retirement_turn(grant, |cx| Ok(OriginalBcfDocumentArchive::close_slot(&mut document, &graph, read, cx))).unwrap().unwrap();",
    ].join("\n"));
const queueStart = block.indexOf("                let mut retired = ");
const queueEnd = block.indexOf(close);
if (queueStart < 0 || queueEnd < 0) throw Error("Changed queue retirement");
const queueClose = block.slice(queueStart, queueEnd).trimEnd().replace("ControlledRetirement::retain(queue)", "ControlledRetirement::retain(output)");
block = block.slice(0, queueStart) + "                if let Some(output) = queue.take() {\n" + queueClose.split("\n").map(line => "    " + line).join("\n") + "\n                }\n" + block.slice(queueEnd);
const body = original.slice(0, start) + "                for turn_limit in [Some(64), None] {\n" + block.split("\n").map(line => "    " + line).join("\n") + "\n                }" + original.slice(end);
const pending = mkdtempSync(target + "-");
const out = join(pending, "tree", path);
mkdirSync(dirname(out), {recursive: true});
writeFileSync(out, body);
const manifest = JSON.stringify([[path, live, preimage, hash(body)]]) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest)}));
