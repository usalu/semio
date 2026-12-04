"""🧪 Source-level gate for nested XML indexed commit original-control routing."""
from pathlib import Path
import xml.etree.ElementTree as ET
root=Path('🧰️framework/🔨️modules/🌱️value/📋️list/🔺️edit/🚚️commit/🦀️.rs')
source=root.read_text()
xml=ET.fromstring('<worksheet><sheetData><row><c r="B2"><f t="array" ref="B2:B4">1+2</f><v>3</v></c></row></sheetData></worksheet>')
assert xml.find('sheetData/row/c/f').attrib['t']=='array'
required=('pub fn requires_original_birth(', 'pub fn requires_original_control(', 'pub fn close_original_birth_step(', 'pub fn advance_original_into', 'pub fn recover_advance_original_into', 'pub fn close_original_into', 'pub fn recover_close_original_into')
missing=[item for item in required if item not in source]
assert not missing, 'original-control entry points missing: '+', '.join(missing)
assert 'self.field.recover_close_original_into' in source and 'self.field.close_original_into' in source
assert 'cursor.recover_close_original_into' in source and 'cursor.close_original_into' in source
assert 'loan_key(' in source
print('source contract exposes original birth/control and recovery for nested XML close')
