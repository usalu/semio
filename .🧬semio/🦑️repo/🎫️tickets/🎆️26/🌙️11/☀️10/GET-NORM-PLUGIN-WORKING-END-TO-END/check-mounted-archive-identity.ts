import fs from "node:fs";
import path from "node:path";

const root = path.join(process.argv[2] ?? ".", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
const cases = JSON.parse(fs.readFileSync(path.join(import.meta.dir, "mounted-archive-identity.json"), "utf8"));
const python = Bun.spawnSync(["python3", "-c", [
  "import json, sqlite3, sys",
  "cases=json.load(sys.stdin)",
  "assert cases['version']==1 and len(cases['cases'])==5",
  "db=sqlite3.connect(':memory:')",
  "for case in cases['cases']:",
  "    a, r = case['active'],case['replacement']",
  "    assert len(a)==len(r)==5 and len(a[4])==len(r[4])==2",
  "    fields=(*a[:4],*a[4],*r[:4],*r[4])",
  "    allowed=db.execute('SELECT ? AND EXISTS (SELECT ?,?,?,?,?,? INTERSECT SELECT ?,?,?,?,?,?)', (case['linked'],*fields)).fetchone()[0]",
  "    assert bool(allowed)==case['eligible'],case['name']",
  "print('SQLite agrees with all five archive authority cases')",
].join("\n")], { stdin: Buffer.from(JSON.stringify(cases)) });
if (python.exitCode !== 0) throw Error(python.stderr.toString());
console.log(python.stdout.toString().trim());

const archive = fs.readFileSync(root + "/🗃️document/🗄️document-archive-load/🦀️.rs", "utf8");
const replacement = fs.readFileSync(root + "/🗃️document/🧾️store-replacement-vocabulary/🦀️.rs", "utf8");
const ladder = fs.readFileSync(root + "/🪜️maintenance-ladder/🦀️.rs", "utf8");
const envelope = fs.readFileSync(root + "/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs", "utf8");
const field = source => source.match(/pub mounted_archive:\s*Option<([^\n]+)>,/)?.[1];
if (field(archive) !== field(replacement) || !field(archive)?.includes("(u64, u64)")) {
  throw Error("replacement loses the active archive decoder identity");
}
const completeChecks = ladder.match(/load\.mounted_archive == Some\(authority\)/g) ?? [];
if (completeChecks.length !== 2
    || !envelope.includes("size_of_val(&active.mounted_archive)")
    || !envelope.includes("replacement.mounted_archive = Some(authority)")
    || !envelope.includes("replacement.mounted_archive != Some(authority)")) {
  throw Error("armed archive, cancellation, and publication must match the complete authority");
}
const jobs = fs.readFileSync(root + "/\u{1f9f5}\uFE0Finstance/\u{1f4c4}\uFE0Fdocs/\u{1f9a0}\uFE0Fenvelope/\u{1f4e5}\uFE0Fstaging/\u{1f9a0}\uFE0Fenvelope-jobs/\u{1f980}\uFE0F.rs", "utf8");
const command = fs.readFileSync(root + "/\u{1f9f5}\uFE0Finstance/\u{1f9fe}\uFE0Ftyped-operations/\u{1f4e5}\uFE0Fstaging/\u{1f4ec}\uFE0Fpublication/\u{1f4ec}\uFE0Ftyped-operation-unit/\u{1f980}\uFE0F.rs", "utf8");
const direct = fs.readFileSync(root + "/\u{1f9f5}\uFE0Finstance/\u{1faa2}\uFE0Fmembers/\u{1f4e5}\uFE0Fstaging/\u{1f5c3}\uFE0Fdocument-load/\u{1f980}\uFE0F.rs", "utf8");
if (!jobs.includes("cx.native_receiving_identity() != Some(decoder)")
    || !jobs.includes("active.mounted_archive = mounted_archive")
    || !jobs.includes("entry.mounted_archive == mounted_archive")
    || !command.includes("load.mounted_archive != Some(")
    || !direct.includes("begin_document_archive_load(operation, archive, pages, admission, merge, None, cx)")) {
  throw Error("mounted archive admission, receipt, and ordinary load ingress must use the actual authority selection");
}
console.log("Native archive and replacement preserve the same authority at both ladder checks");
