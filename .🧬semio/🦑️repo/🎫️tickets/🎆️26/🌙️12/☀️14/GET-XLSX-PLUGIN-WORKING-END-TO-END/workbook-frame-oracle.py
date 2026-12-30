"""🧱 Compare the actual-source workbook frame coordinates with lxml XML edits."""
import json
import os
import pathlib
import subprocess
from lxml import etree

base = pathlib.Path(__file__).parent
fixture = json.loads((base / 'workbook-frame-fixture.json').read_text())
env = dict(os.environ, WORKBOOK_FRAME='1')
output = subprocess.check_output([base / '🗑️generated' / 'workbook-frame-oracle-probe'], env=env, text=True).strip()
sheets, insertion, metadata = output.split('|')
sheets, insertion = int(sheets), int(insertion)
metadata = list(map(int, metadata.split(',')))
assert [sheets, insertion, metadata] == [fixture['sheetsIndex'], fixture['insertionIndex'], fixture['metadataIndices']]
root = etree.fromstring(fixture['xml'].encode())
assert root[sheets].tag == 'sheets'
assert [root[i].tag for i in metadata] == ['definedNames', 'bookViews']
root[sheets].insert(insertion, etree.Element('sheet', name='New'))
assert [node.get('name') for node in root[sheets]] == fixture['expectedSheetNames']
print('lxml workbook frame oracle passed')
