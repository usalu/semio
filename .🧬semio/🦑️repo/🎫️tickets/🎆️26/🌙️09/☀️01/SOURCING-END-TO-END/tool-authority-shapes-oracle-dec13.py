import json, re, sqlite3
from pathlib import Path

root = Path.cwd()
here = Path(__file__).resolve().parent
provider = (root / '🧰️framework/🔨️modules/🎯️action-bus/🦀️.rs').read_text()
consumer = (root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📄️docs/📥️staging/🧾️typed-operations/🦀️.rs').read_text()
variants = set(re.findall(r'^\s*(\w+),', re.search(r'pub enum ToolExecutionShape\s*\{([^}]*)\}', provider, re.S).group(1), re.M))
guard = consumer.split('pub fn require_tool_operation_authority',1)[1].split('if !exact',1)[0]
used = set(re.findall(r'ToolExecutionShape::(\w+)', guard))
assert variants == {'Resumable', 'BoundedFirstStep'} and used == variants, (variants, used)
for item in ['admission.decoded_items <= contract.max_decoded_items','contract.max_work_units_per_step != 0','contract.max_output_bytes != 0','contract.max_step_micros != 0','contract.max_step_micros < semio_framework::ToolExecutionContract::INTERACTIVE_MAX_STEP_MICROS','ToolCancellationPolicy::PerOperation','ToolFreshnessPolicy::ValidateImmediatelyBeforeExposure']:
    assert item in guard, item
db = sqlite3.connect(':memory:')
query = "SELECT :shape IN ('Resumable','BoundedFirstStep') AND :decoded <= :limit AND :work > 0 AND :output > 0 AND :micros > 0 AND :micros < 8000"
cases = json.loads((here / 'tool-authority-shapes-dec13.json').read_text())
for case in cases:
    assert db.execute(query, case).fetchone()[0] == case['expected'], case
print(f'provider and guard agree; {len(cases)} independent SQLite bounds cases passed')
