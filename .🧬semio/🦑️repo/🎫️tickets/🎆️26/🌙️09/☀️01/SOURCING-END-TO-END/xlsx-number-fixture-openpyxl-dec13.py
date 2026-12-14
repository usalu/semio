from pathlib import Path
import json, sys

ticket = Path(__file__).resolve().parent
sys.path.insert(0, str(ticket / '🗑️generated/xlsx-oracle-deps'))
import openpyxl

root = Path.cwd()
dest = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format'
dest.mkdir(parents=True, exist_ok=True)
book = openpyxl.Workbook()
book.active.title = 'Sheet'
cell = book.active['A1']
cell.value = 0.125
cell.number_format = '0.0% \"source\"'
book.save(dest / 'openpyxl.xlsx')
check = openpyxl.load_workbook(dest / 'openpyxl.xlsx', data_only=False)
cell = check['Sheet']['A1']
assert openpyxl.__version__ == '3.1.5'
assert (cell.value, cell.style_id, cell._style.numFmtId, cell.number_format) == (0.125, 1, 164, '0.0% \"source\"')
(dest / '🔣️.json').write_text(json.dumps({'sheet':'Sheet','styleIndex':cell.style_id,'formatId':cell._style.numFmtId,'formatCode':cell.number_format,'numericValue':cell.value}, ensure_ascii=False, indent=2)+'\n')
cells = [
 {'kind':'formula-number','input':'1/8','number':0.125,'en':'0.125','de':'0,125'},
 {'kind':'formula-text','input':'TEXT(A1,0)','text':'hello','en':'hello','de':'hello'},
 {'kind':'formula-error','input':'1/0','text':'#DIV/0!','en':'#DIV/0!','de':'#DIV/0!'},
 {'kind':'inline','input':'123','en':'123','de':'123'},
 {'kind':'shared','input':'=A1','en':'=A1','de':'=A1'},
]
worksheet = '<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData><row r=\"1\"><c r=\"A1\" t=\"str\"><f>\"\"</f><v></v></c><c r=\"B1\" t=\"str\"><f>\"\"</f><v/></c><c r=\"C1\" t=\"str\"><f>\"\"</f></c></row></sheetData></worksheet>'
(dest / '📊️cell-presentation.json').write_text(json.dumps({'cells':cells,'cacheWorksheet':worksheet,'cached':[True,True,False]},ensure_ascii=False,indent=2)+'\n')
print('openpyxl fixture',openpyxl.__version__,cell.style_id,cell._style.numFmtId,cell.number_format)
