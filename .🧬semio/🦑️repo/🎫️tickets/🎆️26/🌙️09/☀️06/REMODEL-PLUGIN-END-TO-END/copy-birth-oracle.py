"""Independent Python and SQLite interpreters of the proposed Copy authority trace."""
import json
import sqlite3
from pathlib import Path

corpus = json.loads(Path(__file__).with_name("copy-birth-traces.json").read_text())
birth = corpus["birth"]
assert corpus["kind"] == "proposed-model-not-wire" and corpus["version"] == 1
assert birth["donor"] != birth["target"] and birth["members"] == 0
assert birth["operation"] == (1 << 62) | birth["sequence"]
fields = tuple(birth)

def python_step(phase, action, matches, funded):
    if not matches:
        return phase, "refused"
    if action == "begin" and phase == "birth":
        return ("intake", "admitted") if funded else (phase, "pending")
    if action == "begin" and phase == "intake":
        return phase, "admitted"
    if action == "verify" and phase == "intake":
        return "verified", "verified"
    if action == "submit" and phase == "verified":
        return "submitted", "submitted"
    if action == "commit" and phase == "submitted":
        return "committed", "committed"
    if action == "cancel" and phase in ("birth", "intake", "verified"):
        return "cancelled", "cancelled"
    if action == "cancel" and phase in ("submitted", "cancelling"):
        return "cancelling", "pending"
    if action == "terminal-cancel" and phase == "cancelling":
        return "cancelled", "cancelled"
    if action == "terminal-fault" and phase in ("submitted", "cancelling"):
        return "fault", "fault"
    return phase, "refused"

sql = sqlite3.connect(":memory:")
sql.execute("create table model (phase text not null)")
sql.execute("insert into model values ('birth')")
sql.execute("create table document (id text primary key, content text not null)")
query = """
select case
 when not :matches then 'refused'
 when :action='begin' and phase='birth' and not :funded then 'pending'
 when :action='begin' and phase in ('birth','intake') then 'admitted'
 when :action='verify' and phase='intake' then 'verified'
 when :action='submit' and phase='verified' then 'submitted'
 when :action='commit' and phase='submitted' then 'committed'
 when :action='cancel' and phase in ('birth','intake','verified') then 'cancelled'
 when :action='cancel' and phase in ('submitted','cancelling') then 'pending'
 when :action='terminal-cancel' and phase='cancelling' then 'cancelled'
 when :action='terminal-fault' and phase in ('submitted','cancelling') then 'fault'
 else 'refused' end from model
"""
update = """
update model set phase = case
 when :outcome='admitted' then 'intake'
 when :outcome in ('verified','submitted','committed','cancelled','fault') then :outcome
 when :outcome='pending' and :action='cancel' then 'cancelling'
 else phase end
"""
count = 0
for case in corpus["cases"]:
    phase = "birth"
    documents = dict(corpus["documents"])
    sql.execute("delete from document")
    sql.executemany("insert into document values (?,?)", documents.items())
    sql.execute("update model set phase='birth'")
    for event in case["events"]:
        candidate = {key: event.get(key, birth[key]) for key in fields}
        matches = candidate == birth and candidate["donor"] != candidate["target"]
        assert sql.execute("select " + " and ".join("? is ?" for _ in fields), tuple(x for k in fields for x in (candidate[k], birth[k]))).fetchone()[0] == matches
        action, funded = event["action"], event.get("funded", True)
        next_phase, actual = python_step(phase, action, matches, funded)
        parameters = {"matches": int(matches), "action": action, "funded": int(funded)}
        independent = sql.execute(query, parameters).fetchone()[0]
        assert actual == independent == event["expect"], (case["name"], event, phase, actual, independent)
        sql.execute(update, {"action": action, "outcome": independent})
        assert sql.execute("select phase from model").fetchone()[0] == next_phase
        if actual == "committed":
            documents[birth["target"]] = documents[birth["donor"]]
            sql.execute("update document set content=(select content from document where id=?) where id=?", (birth["donor"], birth["target"]))
        assert documents[birth["donor"]] == corpus["documents"][birth["donor"]]
        assert dict(sql.execute("select id, content from document")) == documents
        phase = next_phase
        count += 1
print(f"{len(corpus['cases'])} neutral traces, {count} transitions: Python and SQLite agree")
