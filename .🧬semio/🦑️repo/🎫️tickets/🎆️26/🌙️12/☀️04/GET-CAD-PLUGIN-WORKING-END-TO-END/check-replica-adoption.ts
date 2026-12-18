const path = process.argv[2];
if (!path) throw Error("Adoption fixture path required");
const oracle = Bun.spawnSync(["python3", "-c", `import hashlib, json, sqlite3, sys
with open(sys.argv[1], encoding="utf-8") as fixture:
    cases = json.load(fixture)
db = sqlite3.connect(":memory:")
db.create_function("sha256", 1, lambda value: None if value is None else hashlib.sha256(value.encode()).hexdigest())
for case in cases:
    (result,) = db.execute("SELECT CASE WHEN sha256(?) = sha256(?) THEN 0 WHEN ? IS NULL AND ? = 'b' THEN 1 ELSE NULL END", (case["local"], case["head"], case["local"], case["origin"])).fetchone()
    assert result == case["unverified"], (case["path"], result)
print(f"{len(cases)} replica adoption cases match SQLite and hashlib")
`, path], { stdout: "inherit", stderr: "inherit" });
if (oracle.exitCode !== 0) process.exit(oracle.exitCode ?? 1);
