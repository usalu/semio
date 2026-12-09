from pathlib import Path
import re
p = Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/🧭️runner/🧪️tests/🧫️fixtures/direct-native.json')
s = p.read_text()
pattern = r'("manifest": "([^"]+)",\n\s+"program": "repo",\n\s+"arguments": \[\n(?:[^\n]*\n)*?\s+"test",\n)(\s+"-p",)'
s, count = re.subn(pattern, lambda m: m[1] + '          "--manifest-path",\n          "' + m[2] + '",\n' + m[3], s)
if not count:
    raise SystemExit('no fixture selections found')
p.write_text(s)
