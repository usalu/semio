from pathlib import Path
import json
import re
import sqlite3

root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).resolve().parent
fixture=json.loads((ticket/'broker-busy-budget.json').read_text(encoding="utf-8"))
source=(root/'🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs').read_text(encoding="utf-8")
def value(pattern):
 return int(re.search(pattern,source).group(1).replace("_",""))
assert value(r"const PIPE_BUSY_ATTEMPTS: u32 = (\d+);")==fixture["innerAttempts"]
assert value(r"const PIPE_BUSY_DELAY: Duration = Duration::from_millis\((\d+)\);")==fixture["innerDelayMs"]
assert value(r"const ADMISSION_ATTEMPTS: u32 = (\d+);")==fixture["outerAttempts"]
assert 'Duration::from_secs((1u64 << attempt).min(15))' in source
with sqlite3.connect(":memory:") as db:
 row=db.execute("select (?1-1)*?2*?3 + (select sum(value) from json_each(?4))",(fixture["innerAttempts"],fixture["innerDelayMs"],fixture["outerAttempts"],json.dumps(fixture["outerDelayMs"]))).fetchone()
 assert row==(fixture["maximumSleepMs"],)
assert fixture["outerDelayMs"]==[min(1<<n,15)*1000 for n in range(1,fixture["outerAttempts"])]
print("Windows busy retry maximum sleep:",fixture["maximumSleepMs"],"ms")
