"""🔍 Compare worksheet information results with formulas and openpyxl."""
from io import BytesIO
import formulas
from openpyxl import Workbook, load_workbook

cases = {
    '=ISREF(1/0)': False,
    '=ISODD(-3.9)': True,
    '=ISEVEN("2.1")': True,
    '=TYPE(1/0)': 16,
    '=TYPE("text")': 2,
    '=TYPE(TRUE)': 4,
    '=N("3")': 0,
    '=N(TRUE)': 1,
    '=ERROR.TYPE(1/0)': 2,
    '=ERROR.TYPE(#N/A)': 7,
}
for expression, expected in cases.items():
    actual = formulas.Parser().ast(expression)[1].compile()()
    assert actual == expected, (expression, actual, expected)
for expression, expected in [('=ISODD(TRUE)', '#VALUE!'), ('=N(1/0)', '#DIV/0!'), ('=ERROR.TYPE(1)', '#N/A')]:
    assert str(formulas.Parser().ast(expression)[1].compile()()).strip('[]') == expected
book = Workbook()
book.active['A1'] = '=1+2'
book.active['A2'] = 'text'
buffer = BytesIO()
book.save(buffer)
buffer.seek(0)
read = load_workbook(buffer, data_only=False).active
assert read['A1'].data_type == 'f' and read['A1'].value == '=1+2'
assert read['A2'].data_type != 'f'
