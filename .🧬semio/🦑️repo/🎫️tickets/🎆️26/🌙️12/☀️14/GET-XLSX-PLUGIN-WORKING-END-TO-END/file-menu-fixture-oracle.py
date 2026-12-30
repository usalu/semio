"""Independently verify both staged File-menu journey workbook inputs."""
from json import loads
from pathlib import Path
from subprocess import run
import sys
from openpyxl import load_workbook
here=Path(__file__).resolve().parent
spec=loads((here/'file-menu-journey.json').read_text())
for kind in ('first','second'):
    expected=spec[kind]
    book=load_workbook(here/'🗑️generated/file-menu-journey'/f'{kind}.xlsx')
    assert book.sheetnames==[expected['sheet']]
    for cell in expected['cells']: assert book.active[cell['ref']].value==cell['value']
out=here/'🗑️generated/file-menu-journey'
expect=out/'simulated-export.expect.json'
for name, code in [('simulated-export.xlsx',0),('first.xlsx',1)]:
    result=run([sys.executable,'-I',str(here/'xlsx-window-model-oracle.py'),str(out/name),str(expect)],capture_output=True,text=True)
    assert result.returncode==code,(name,result.stdout,result.stderr)
print('openpyxl verified staged inputs and accepts the simulated edit while rejecting the original')
