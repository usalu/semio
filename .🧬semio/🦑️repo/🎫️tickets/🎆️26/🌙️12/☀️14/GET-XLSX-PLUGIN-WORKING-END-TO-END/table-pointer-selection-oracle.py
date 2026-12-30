import json
from pathlib import Path
from openpyxl.utils.cell import coordinate_from_string, column_index_from_string
fixture = json.loads(Path('🧰️framework/🔨️modules/🖱️ui/🧪️tests/🧫️fixtures/📊️table-picks/🔣️.json').read_text())
def position(value):
    col, row = coordinate_from_string(value.split('!', 1)[1])
    return row, column_index_from_string(col)
for scenario in fixture['scenarios'][:3]:
    anchor = None
    outcomes = []
    for step in scenario['steps']:
        row, col = position(step['cell'])
        if step.get('shift') and anchor:
            top, bottom = sorted((anchor[0], row))
            left, right = sorted((anchor[1], col))
            selected = [cell for source in fixture['rows'] for cell in source['cellIds'] if top <= position(cell)[0] <= bottom and left <= position(cell)[1] <= right]
            outcomes.append({'merge':'replace','ids':selected})
        else:
            anchor = (row, col)
            outcomes.append({'merge':'invertive' if step.get('ctrl') or step.get('meta') else 'subtractive' if step.get('alt') else 'replace','ids':[step['cell']]})
    assert outcomes == scenario['intents'], scenario['name']
    print(scenario['name'], 'passed')
scenario = fixture['scenarios'][3]
anchor = None
dragging = False
last = None
outcomes = []
for step in scenario['steps']:
    if step['gesture'] == 'mouseDown':
        anchor = position(step['cell'])
        last = step['cell']
        dragging = True
        outcomes.append({'merge':'replace','ids':[last]})
    elif step['gesture'] == 'mouseUp':
        dragging = False
    elif dragging and step['gesture'] == 'mouseEnter' and step['cell'] != last:
        last = step['cell']
        row, col = position(last)
        top, bottom = sorted((anchor[0], row))
        left, right = sorted((anchor[1], col))
        ids = [cell for source in fixture['rows'] for cell in source['cellIds'] if top <= position(cell)[0] <= bottom and left <= position(cell)[1] <= right]
        outcomes.append({'merge':'replace','ids':ids})
assert outcomes == scenario['intents'], scenario['name']
print(scenario['name'], 'passed')
