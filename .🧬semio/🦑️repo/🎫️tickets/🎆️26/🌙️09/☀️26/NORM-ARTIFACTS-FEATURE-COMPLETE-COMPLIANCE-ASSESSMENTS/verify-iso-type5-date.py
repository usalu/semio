"""📅 Compare the restored production UTC timestamp validator with Python datetime."""
from datetime import datetime
from pathlib import Path
import json
import re
import subprocess
import sys

base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any')
source = (base / '🧬️schema/📸️snapshot/📚️part-1-catalogue/🦀️.rs').read_text()
function = source[source.index('pub fn valid_type5_assessed_at('):source.index('/// 🧩️ Product variant')]
values = ['2024-02-29T12:34:56.123Z', '2024-02-29T12:34:56Z', '2023-02-29T12:00:00Z', '0000-01-01T00:00:00Z', '2024-01-01T00:00:60Z', '2024-01-01T00:00:00+01:00', '2024-01-01T00:00:00.Z']
rust = [function, 'fn main() {\n']
for value in values:
    try:
        if not re.fullmatch(r'\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?Z', value):
            raise ValueError()
        datetime.fromisoformat(value[:-1] + '+00:00')
        valid = True
    except ValueError:
        valid = False
    rust.append(f'assert_eq!(valid_type5_assessed_at({json.dumps(value)}), {str(valid).lower()});\n')
rust.append(f'println!("Production timestamp agrees with Python datetime on {len(values)} cases"); }}\n')
out = Path(__file__).parent / '🗑️generated' / 'type5-date'
out.mkdir(parents=True, exist_ok=True)
path = out / 'main.rs'
path.write_text(''.join(rust))
subprocess.run([sys.argv[1], str(path), '-o', str(out / 'witness')], check=True)
subprocess.run([str(out / 'witness')], check=True)
