from pathlib import Path
import json
import sqlite3
import subprocess

ticket = Path(__file__).parent
rows = json.loads((ticket / "disk-floor-relief-cases.json").read_text())
with sqlite3.connect(":memory:") as db:
    expected = []
    for row in rows:
        wanted = db.execute(
            "select case when :code='ENOSPC' then 1 else 0 end, "
            "case when :code='ENOSPC' and :freed>=:need then 2 else 1 end, "
            "case when :code<>'ENOSPC' or :freed<:need then 'original' when :retryFails then 'retry' else 'ok' end",
            row,
        ).fetchone()
        expected.append(list(wanted))
policy = json.loads(Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔣️.json").read_text())
totals = (50 * 2**30, 245 * 2**30)
rules = policy["platforms"]
test = '''
const module = await import("./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🛡️floor/🟦️.ts");
const [rows, totals] = JSON.parse(process.argv.at(-1));
const results = [];
for (const row of rows) {
  let runs=0, reliefs=0;
  const original=Object.assign(new Error("first"),{code:row.code});
  const retry=Object.assign(new Error("retry"),{code:"ENOSPC"});
  const run=async()=>{runs++;if(runs===1)throw original;if(row.retryFails)throw retry;return "ok";};
  const relieve=async()=>{reliefs++;return row.freed;};
  let outcome;
  try {outcome=await module.withEnospcReliefV1(run,relieve,{needBytes:row.need});}
  catch(error){outcome=error===original?"original":error===retry?"retry":"other";}
  results.push([reliefs,runs,outcome]);
}
console.log(JSON.stringify({results, platform:process.platform, marks:totals.map(module.repositoryHostFloorBytesV1)}));
'''
run = subprocess.run(["repo","tools","exec","--light","bun","--","-e",test,"--",json.dumps([rows, totals])], capture_output=True, text=True, check=True)
actual = json.loads(next(line for line in run.stdout.splitlines() if line.startswith('{"results"')))
assert expected == actual["results"], actual
rule = rules.get(actual["platform"], rules["linux"])["hard"]
align = policy["alignBytes"]
marks = [min(rule["bytes"], max(align, total * rule["percent"] // (100 * align) * align)) for total in totals]
assert marks == actual["marks"], actual
print("Four SQLite relief cases and two integer host-watermark cases passed.")
