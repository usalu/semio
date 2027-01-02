from pathlib import Path
import itertools, json, sqlite3
root = Path(__file__).parent
fixture = json.loads((root / "receiver-close-guard-fixture.json").read_text())
source = Path("🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧬️protocol/♻️backing/🦀️.rs").read_text()
scope = source.split(" fn check_scope(", 1)[1].split(" fn check_recovery(", 1)[0]
recovery = source.split(" fn check_recovery(", 1)[1].split(" fn drive<", 1)[0]
assert scope.index("has_answer&&self.selected.is_none()") < scope.index("effect.invocation()") < scope.index("original.original_work()") < scope.index("self.work.is_some_and")
markers = ["if !recover", "selected.invocation!=Some(invocation)", "selected.grant!=grant", "selected.body!=body||selected.original!=original||selected.loan!=loan", "selected.address!=address||selected.retired!=retired"]
assert [recovery.index(m) for m in markers] == sorted(recovery.index(m) for m in markers)
db = sqlite3.connect(":memory:")
case = "select case when not ? then 'requires recovery' when not ? then 'invocation' when not ? then 'grant' when not (? and ? and ?) then 'close request' when not (? and ?) then 'physical owner' else 'ok' end"
def model(v):
    recovery, invocation, grant, body, original, loan, address, retired = v
    if not recovery: return "requires recovery"
    if not invocation: return "invocation"
    if not grant: return "grant"
    if not (body and original and loan): return "close request"
    if not (address and retired): return "physical owner"
    return "ok"
for values in itertools.product((0, 1), repeat=8): assert model(values) == db.execute(case, values).fetchone()[0]
assert model((1,) * 8) == fixture["expected"]["allValid"]
for i, name in enumerate(fixture["cases"]):
    values = [1] * 8; values[i] = 0
    expected = fixture["expected"]["notRecovering" if i == 0 else name]
    assert model(values) == expected
print("256 recovery combinations agree with SQLite; source guard order preserved")
