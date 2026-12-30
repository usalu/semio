"""Independently verify the freeze journey input and saved-pane assertion oracle."""
from json import dumps, loads
from pathlib import Path
from subprocess import run
import sys
from openpyxl import load_workbook
here=Path(__file__).resolve().parent
spec=loads((here/'freeze-menu-journey.json').read_text())
out=here/'🗑️generated/freeze-menu-journey'
source=out/'input.xlsx'
book=load_workbook(source);sheet=book[spec['sheet']]
assert book.sheetnames==[spec['sheet']] and sheet.freeze_panes is None
assert sheet['A1'].value==spec['header'] and sheet['A2'].value==spec['rowPrefix']+'2'
assert sheet[f"A{spec['rowCount']}"].value==spec['rowPrefix']+str(spec['rowCount'])
for pane,name in [('A2','simulated-frozen'),(None,'simulated-unfrozen')]:
    sheet.freeze_panes=pane;target=out/f'{name}.xlsx';book.save(target)
    reopened=load_workbook(target);assert reopened.active.freeze_panes==pane
    expected=out/f'{name}.expect.json';expected.write_text(dumps({'sheetNames':[spec['sheet']],'freeze':{spec['sheet']:pane},'cells':{f"{spec['sheet']}!A1":spec['header'],f"{spec['sheet']}!A2":spec['rowPrefix']+'2'}}))
    result=run([sys.executable,'-I',str(here/'xlsx-window-model-oracle.py'),str(target),str(expected)],capture_output=True,text=True)
    assert result.returncode==0,(name,result.stdout,result.stderr)
    wrong=out/'opposite.expect.json';wrong.write_text(dumps({'sheetNames':[spec['sheet']],'freeze':{spec['sheet']:None if pane else 'A2'}}))
    rejected=run([sys.executable,'-I',str(here/'xlsx-window-model-oracle.py'),str(target),str(wrong)],capture_output=True,text=True)
    assert rejected.returncode==1,(name,rejected.stdout,rejected.stderr)
print('openpyxl verified input and accepts each simulated pane while rejecting its opposite')
