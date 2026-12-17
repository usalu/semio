"""🧪 Run exact actor custody code and the independent SQLite commit law."""

from hashlib import sha256
import json
from pathlib import Path
import sqlite3
import sys

stage = Path(".cache/drtake")
paths = json.loads((stage / "stage.json").read_bytes())["bases"]
for path, digest in paths.items():
    if digest is None:
        assert not Path(path).exists()
    else:
        assert sha256(Path(path).read_bytes()).hexdigest() == digest
body = next(path for path in paths if path.endswith("🌳️tree-range/🦀️.rs"))
tests = next(path for path in paths if path.endswith("🌳️tree-range/🧪️tests/🦀️.rs"))
body = (stage / "tree" / body).read_text().split("\n",1)[1].split("#[cfg(test)]",1)[0]
tests = (stage / "tree" / tests).read_text()
cases = json.loads((Path(__file__).parent / "draw-range-commit-custody-cases.json").read_bytes())
prefix = """
mod protocol {
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct LocalInteractionIdentity {
        pub app_instance_id: u32, pub generation: u64,
        pub revision: [u8;32], pub document_revision: [u8;32], pub topology_revision: [u8;32],
    }
}
mod tree_range {
"""
cases_rust = ""
with sqlite3.connect(":memory:") as sql:
    for case in cases:
        applied, retained = sql.execute("select not (?1 or ?2 or ?3), ?1 or ?2 or ?3", (case["wrong_scope"],case["wrong_lease"],case["refusal"])).fetchone()
        assert bool(applied) == case["applied"] and bool(retained) == case["retained"],case["name"]
        scope = "Source { expansion: ORIGINAL.expansion + 1, ..ORIGINAL }" if case["wrong_scope"] else "ORIGINAL"
        lease = "TreeRangeLease::from_sequence(lease.sequence()+1).unwrap()" if case["wrong_lease"] else "lease"
        apply = "Err::<&str, _>((targets, ()))" if case["refusal"] else "Ok::<_, (&str, ())>(targets)"
        result = "Ok(Some(\"candidate\"))" if applied else "Err(())" if case["refusal"] and not case["wrong_scope"] and not case["wrong_lease"] else "Ok(None)"
        expected = 'Some(Some("candidate"))' if retained else "None"
        cases_rust += f"""
#[test]
fn law_{case['name']}() {{
    let mut candidates=TreeRangeCandidates::default();
    let lease=candidates.begin(ORIGINAL).unwrap().0;
    assert_eq!(candidates.finish(lease,&ORIGINAL,"candidate"),Ok(()));
    assert_eq!(candidates.commit_with({lease},&{scope},|targets| {apply}),{result});
    assert_eq!(candidates.cancel(lease,&ORIGINAL),{expected});
}}
"""
out = Path(sys.argv[1])
out.parent.mkdir(parents=True, exist_ok=True)
out.write_text(prefix + body + "\n#[cfg(test)] mod tests {\n" + tests + cases_rust + "\n}\n}\n")
print(len(cases), "independent SQLite commit cases")
