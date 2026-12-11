"""🔬 Builds a standalone test of the exact native pattern function and neutral cases."""
import json
from pathlib import Path
root = Path.cwd()
source = root / '🧰️framework/🔨️modules/🏃️process/🧬️record-schema/🦀️.rs'
fixture = root / '🧰️framework/🔨️modules/🏃️process/🧬️record-schema/🧪️tests/🔣️.json'
ticket = Path(__file__).parent
body = source.read_text().split('pub(crate) fn pattern', 1)[1].split('\npub fn validates', 1)[0]
cases = json.loads(fixture.read_text())
lines = ['fn address_parts(_: &str) -> Option<()> { None }', 'fn pattern' + body, '#[test] fn neutral_cases() {']
for case in cases['cases']:
    lines.append('assert_eq!(pattern(' + json.dumps(case['value']) + ',' + json.dumps(cases['pattern']) + '),' + str(case['valid']).lower() + ');')
lines.append('}')
(ticket / '🗑️generated' / 'capacity-pattern.rs').write_text('\n'.join(lines))
