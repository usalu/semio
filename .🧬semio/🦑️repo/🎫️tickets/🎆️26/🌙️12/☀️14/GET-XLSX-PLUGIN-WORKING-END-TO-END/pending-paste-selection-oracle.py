import json
from pathlib import Path
from openpyxl.utils.cell import range_boundaries, get_column_letter

fixture = json.loads(Path('🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/🔣️.json').read_text())['pendingPaste']
sheet, start = fixture['start'].split('!')
end_sheet, end = fixture['end'].split('!')
assert sheet == end_sheet
left, top, right, bottom = range_boundaries(f'{start}:{end}')
rectangle = [f'{sheet}!{get_column_letter(column)}{row}' for row in range(top, bottom + 1) for column in range(left, right + 1)]
assert fixture['picks'] == [fixture['start'], *rectangle]
print('openpyxl paste pointer rectangle: pass')
