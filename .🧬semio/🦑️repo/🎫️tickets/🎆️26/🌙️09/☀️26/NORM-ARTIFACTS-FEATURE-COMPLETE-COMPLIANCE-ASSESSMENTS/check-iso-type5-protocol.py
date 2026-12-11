from pathlib import Path
import re

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
subset = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'
binary = subset / '🚪️io/💾️binary/🧬️mutations'
text = subset / '🚪️io/📝️text/🧬️mutations/🦀️.rs'
records = re.findall(r'^record (\S+) tag=(\d+)$', (binary / '📡️.protocol.semio').read_text(encoding='utf-8'), re.M)
assert len(records) == len({name for name, _ in records}) == len({tag for _, tag in records})
assert ('set-product-type5-evidence', '29') in records
binary_code = (binary / '🦀️.rs').read_text(encoding='utf-8')
text_code = text.read_text(encoding='utf-8')
assert binary_code.count('Iso16757Mutation::SetProductType5Evidence(') == 3
assert text_code.count('Iso16757Mutation::SetProductType5Evidence(') >= 2
print(f'{len(records)} unique protocol tags; Type 5 text and binary dispatch present')
