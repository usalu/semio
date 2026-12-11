from pathlib import Path
from datetime import datetime
import re, subprocess, sys
root = Path.cwd()
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot'
source = (base / '📚️part-1-catalogue/🦀️.rs').read_text()
start = source.index('pub fn valid_type5_assessed_at(')
end = source.index('\n}\n', start) + 2
function = source[start:end]
program = function + '\nfn main(){ for s in std::env::args().skip(1){println!("{}",valid_type5_assessed_at(&s));}}\n'
out = Path(__file__).parent / '🗑️generated/iso-type5-calendar'
out.parent.mkdir(exist_ok=True)
subprocess.run([sys.argv[1], '--edition=2021', '-', '-o', str(out)], input=program, text=True, check=True)
rows = [line.split('\t') for line in (base / '🧪️tests/🪪️capability/type5-time.tsv').read_text().splitlines()]
actual = subprocess.check_output([out, *(row[0] for row in rows)], text=True).splitlines()
for (timestamp, expected), rust in zip(rows, actual, strict=True):
    try:
        parsed = datetime.fromisoformat(timestamp.replace('Z', '+00:00'))
        oracle = bool(re.fullmatch(r'(?!0000)\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z', timestamp)) and parsed.year > 0
    except ValueError:
        oracle = False
    assert (rust == 'true') == oracle == (expected == '1'), (timestamp, rust, oracle, expected)
print(f'passed {len(rows)} Type 5 UTC calendar cases against Python datetime')
