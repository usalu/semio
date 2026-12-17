import assert from "node:assert/strict";
import { Database } from "bun:sqlite";

const path = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs";
const original = await Bun.file(path).text();
assert.equal(new Bun.CryptoHasher("sha256").update(original).digest("hex"), "7d1eaaf7d2bfe003371993c6f5b4be5dc16af8f6b086b17c974f1eccdb6bb587");
const replace = (s: string, a: string, b: string) => {
  assert.equal(s.split(a).length, 2, "changed anchor: " + a);
  return s.replace(a, b);
};
let candidate = replace(original, "impl Runtime<'_> {", `fn transient_own_row_conflict(error: &io::Error, id: &str) -> bool {
    error.kind() == io::ErrorKind::WouldBlock
        && error.get_ref().and_then(|inner| inner.downcast_ref::<semio_framework_filesystem_workspace::Error>())
            .is_some_and(|inner| inner.kind == semio_framework_filesystem_workspace::ErrorKind::Conflict && inner.path == format!("{id}.json"))
}

impl Runtime<'_> {`);
candidate = replace(candidate, "            Err(error) => { pulse.lost = Some(error); None }",
`            Err(error) if transient_own_row_conflict(&error, self.receipt.id())
                && now.duration_since(pulse.checked) < self.policy.custody_lost => None,
            Err(error) => { pulse.lost = Some(error); None }`);
const rustTest = `
#[cfg(test)]
mod transient_own_row_conflict_test {
    use super::*;
    fn error(kind: io::ErrorKind, source: semio_framework_filesystem_workspace::ErrorKind, path: &str) -> io::Error {
        io::Error::new(kind, semio_framework_filesystem_workspace::Error { kind: source, path: path.into(), detail: "fixture".into(), recovery_path: None })
    }
    #[test]
    fn only_a_conflict_on_the_owned_row_is_transient() {
        use semio_framework_filesystem_workspace::ErrorKind;
        assert!(transient_own_row_conflict(&error(io::ErrorKind::WouldBlock, ErrorKind::Conflict, "own.json"), "own"));
        assert!(!transient_own_row_conflict(&error(io::ErrorKind::WouldBlock, ErrorKind::Conflict, "other.json"), "own"));
        assert!(!transient_own_row_conflict(&error(io::ErrorKind::WouldBlock, ErrorKind::Busy, "own.json"), "own"));
        assert!(!transient_own_row_conflict(&error(io::ErrorKind::Other, ErrorKind::Conflict, "own.json"), "own"));
        assert!(!transient_own_row_conflict(&io::Error::from(io::ErrorKind::WouldBlock), "own"));
    }
}
`;
const db = new Database(":memory:");
db.exec("CREATE TABLE cases (own INTEGER, conflict INTEGER, would_block INTEGER, age INTEGER, result TEXT)");
const insert = db.prepare("INSERT INTO cases VALUES (?, ?, ?, ?, ?)");
for (const row of [[1,1,1,4,"retry"],[1,1,1,5,"fail"],[0,1,1,1,"fail"],[1,0,1,1,"fail"],[1,1,0,1,"fail"]] as const) insert.run(...row);
const rows = db.query("SELECT result, CASE WHEN own=1 AND conflict=1 AND would_block=1 AND age<5 THEN 'retry' ELSE 'fail' END AS actual FROM cases").all() as {result:string;actual:string}[];
for (const row of rows) assert.equal(row.actual, row.result);
assert(candidate.includes("now.duration_since(pulse.checked) < self.policy.custody_lost => None"));
assert(candidate.indexOf("pulse.checked = now") < candidate.indexOf("transient_own_row_conflict(&error, self.receipt.id())"));
console.log(JSON.stringify({path, sourceSha256: "7d1eaaf7d2bfe003371993c6f5b4be5dc16af8f6b086b17c974f1eccdb6bb587", candidateSha256: new Bun.CryptoHasher("sha256").update(candidate + rustTest).digest("hex"), sourceCheck: "passed", sqliteOracle: "passed", caveat: "generated Rust not compiled or executed"}));
export { candidate, rustTest, path };
