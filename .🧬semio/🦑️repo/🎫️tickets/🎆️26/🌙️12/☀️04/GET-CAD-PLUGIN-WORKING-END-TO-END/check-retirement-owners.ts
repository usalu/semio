import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
const fixture = fileURLToPath(new URL("./retirement-owners.json", import.meta.url));
const registry = "/Users/ueli/Documents/semio/📋️build-owners.json";
const cases: {name:string;registered:boolean}[] = JSON.parse(readFileSync(fixture, "utf8"));
const owners: {name:string;manifest:string}[] = JSON.parse(readFileSync(registry, "utf8")).owners;
const result = cases.map(test => owners.some(owner => owner.name === test.name));
const oracle = Bun.spawnSync(["python3", "-c", `import json, pathlib, sqlite3, sys
fixture, registry = (pathlib.Path(name) for name in sys.argv[1:])
db = sqlite3.connect(":memory:")
cases = json.loads(fixture.read_text(encoding="utf-8"))
query = "SELECT EXISTS(SELECT 1 FROM json_each(?, '$.owners') WHERE json_extract(value, '$.name') = ?)"
print(json.dumps([bool(db.execute(query, (registry.read_text(encoding="utf-8"), case["name"])).fetchone()[0]) for case in cases]))
`, fixture, registry], { stderr: "inherit" });
if (oracle.exitCode !== 0 || JSON.stringify(result) !== JSON.stringify(JSON.parse(oracle.stdout.toString()))) throw Error("Owner oracle disagrees");
for (const [i,test] of cases.entries()) if (result[i] !== test.registered) throw Error("Incorrect owner registration: " + test.name);
console.log("Three owner registrations match SQLite");
