"""🧭️ Runs the SQL oracle embedded in the manifest app-scopes bun test through Python's sqlite3 when bun is not installed. Usage: app-scopes-oracle-run.py <manifest-dir>"""
import json, re, sqlite3, sys
root = sys.argv[1]
sql = re.search(r"const SQL=`(.*?)`;", open(f"{root}/🧪️tests/🔬️app-scopes/🟦️.ts").read(), re.S).group(1)
cases = json.load(open(f"{root}/🧪️tests/🧫️fixtures/🧭️app-scopes.json"))["cases"]
bad = 0
for row in cases:
    db = sqlite3.connect(":memory:")
    db.executescript("CREATE TABLE tool(id TEXT,ambient INTEGER); CREATE TABLE utility(id TEXT); CREATE TABLE interaction(id TEXT); CREATE TABLE panel(id TEXT,by_app INTEGER); CREATE TABLE owner(interaction_id TEXT,kind TEXT,ref TEXT); CREATE TABLE slot(panel_id TEXT,kind TEXT,ref TEXT)")
    db.executemany("INSERT INTO tool VALUES (?,0)", [(i,) for i in row["tools"]])
    db.executemany("INSERT INTO tool VALUES (?,1)", [(i,) for i in row["ambientTools"]])
    db.executemany("INSERT INTO utility VALUES (?)", [(i,) for i in row["utilities"]])
    db.executemany("INSERT INTO interaction VALUES (?)", [(i,) for i in row["interactions"]])
    db.executemany("INSERT INTO panel VALUES (?,?)", [(p["id"], 0 if p["bodyKey"].startswith("framework.body.") else 1) for p in row["panels"]])
    db.executemany("INSERT INTO owner VALUES (?,?,?)", [(e["interactionId"], e["owner"]["kind"], e["owner"].get("id", "")) for e in row["interactionOwners"]])
    db.executemany("INSERT INTO slot VALUES (?,?,?)", [(e["panelTabId"], e["slot"]["kind"], e["slot"].get("id", "")) for e in row["panelSlots"]])
    found = [f"{c}:{s}" for c, s in db.execute(sql)]
    if found != sorted(row["violations"]):
        bad += 1
        print("DISAGREE", row["name"], found, row["violations"])
print(f"{len(cases)} cases checked, {bad} disagree")
sys.exit(1 if bad else 0)
