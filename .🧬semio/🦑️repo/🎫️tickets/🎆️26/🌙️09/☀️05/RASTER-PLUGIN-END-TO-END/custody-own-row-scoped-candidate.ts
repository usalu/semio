import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
const path = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📜️receipt/🦀️.rs";
const original = await Bun.file(path).text();
assert.equal(new Bun.CryptoHasher("sha256").update(original).digest("hex"), "7d1eaaf7d2bfe003371993c6f5b4be5dc16af8f6b086b17c974f1eccdb6bb587");
const replace = (s: string, a: string, b: string) => {
  assert.equal(s.split(a).length, 2, "changed anchor: " + a);
  return s.replace(a, b);
};
let candidate = replace(original, "impl Runtime<'_> {", `#[derive(Debug)]
struct OwnGrantReadConflict(io::Error);

impl std::fmt::Display for OwnGrantReadConflict {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { std::fmt::Display::fmt(&self.0, formatter) }
}

impl std::error::Error for OwnGrantReadConflict {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> { Some(&self.0) }
}

fn classify_own_grant_read(error: io::Error, id: &str) -> io::Error {
    if error.kind() == io::ErrorKind::WouldBlock
        && error.get_ref().and_then(|inner| inner.downcast_ref::<semio_framework_filesystem_workspace::Error>())
            .is_some_and(|inner| inner.kind == semio_framework_filesystem_workspace::ErrorKind::Conflict && inner.path == format!("{id}.json"))
    {
        io::Error::new(io::ErrorKind::WouldBlock, OwnGrantReadConflict(error))
    } else { error }
}

impl Runtime<'_> {`);
candidate = replace(candidate, "        let (row, modified) = transaction.read_grant_stamped(id)?.ok_or_else(lost_grant)?;",
"        let (row, modified) = transaction.read_grant_stamped(id).map_err(|error| classify_own_grant_read(error, id))?.ok_or_else(lost_grant)?;");
candidate = replace(candidate, "            Err(error) => { pulse.lost = Some(error); None }",
`            Err(error) if error.get_ref().is_some_and(|inner| inner.is::<OwnGrantReadConflict>())
                && now.duration_since(pulse.checked) < self.policy.custody_lost => None,
            Err(error) => { pulse.lost = Some(error); None }`);
const rustTest = `
#[cfg(test)]
mod own_grant_read_conflict_test {
    use super::*;
    fn error(kind: io::ErrorKind, source: semio_framework_filesystem_workspace::ErrorKind, path: &str) -> io::Error {
        io::Error::new(kind, semio_framework_filesystem_workspace::Error { kind: source, path: path.into(), detail: "fixture".into(), recovery_path: None })
    }
    fn marked(error: io::Error) -> bool {
        classify_own_grant_read(error, "own").get_ref().is_some_and(|inner| inner.is::<OwnGrantReadConflict>())
    }
    #[test]
    fn only_a_conflict_in_the_own_grant_read_is_marked() {
        use semio_framework_filesystem_workspace::ErrorKind;
        assert!(marked(error(io::ErrorKind::WouldBlock, ErrorKind::Conflict, "own.json")));
        assert!(!marked(error(io::ErrorKind::WouldBlock, ErrorKind::Conflict, "other.json")));
        assert!(!marked(error(io::ErrorKind::WouldBlock, ErrorKind::Busy, "own.json")));
        assert!(!marked(error(io::ErrorKind::Other, ErrorKind::Conflict, "own.json")));
        assert!(!marked(io::Error::from(io::ErrorKind::WouldBlock)));
    }
}
`;
const db = new Database(":memory:");
db.exec("CREATE TABLE cases (phase INTEGER, own INTEGER, conflict INTEGER, would_block INTEGER, age INTEGER, result TEXT)");
const insert = db.prepare("INSERT INTO cases VALUES (?, ?, ?, ?, ?, ?)");
for (const row of [[1,1,1,1,4,"retry"],[1,1,1,1,5,"fail"],[0,1,1,1,1,"fail"],[1,0,1,1,1,"fail"],[1,1,0,1,1,"fail"],[1,1,1,0,1,"fail"]] as const) insert.run(...row);
const rows = db.query("SELECT result, CASE WHEN phase=1 AND own=1 AND conflict=1 AND would_block=1 AND age<5 THEN 'retry' ELSE 'fail' END AS actual FROM cases").all() as {result:string;actual:string}[];
for (const row of rows) assert.equal(row.actual, row.result);
assert.equal(candidate.split("map_err(|error| classify_own_grant_read(error, id))").length, 2);
assert(candidate.includes("now.duration_since(pulse.checked) < self.policy.custody_lost => None"));
console.log(JSON.stringify({path, sourceSha256: "7d1eaaf7d2bfe003371993c6f5b4be5dc16af8f6b086b17c974f1eccdb6bb587", candidateSha256: new Bun.CryptoHasher("sha256").update(candidate + rustTest).digest("hex"), sourceCheck: "passed", sqliteOracle: "passed", caveat: "generated Rust not compiled or executed"}));
export { candidate, rustTest, path };
