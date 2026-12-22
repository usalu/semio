"""📅 Check calendar expressions and serials against formulas and openpyxl."""
import datetime
import formulas
from openpyxl.utils.datetime import CALENDAR_MAC_1904, to_excel

cases = {
    '=DATE(1900,2,29)': 60,
    '=DATE(1900,3,1)': 61,
    '=YEAR(60)': 1900,
    '=MONTH(60)': 2,
    '=DAY(60)': 29,
    '=DATE(2024,13,1)': 45658,
    '=DATE(2024,3,0)': 45351,
}
for expression, expected in cases.items():
    assert float(formulas.Parser().ast(expression)[1].compile()()) == expected
assert to_excel(datetime.datetime(2024, 1, 1), CALENDAR_MAC_1904) == 43830
assert to_excel(datetime.datetime(1904, 1, 1), CALENDAR_MAC_1904) == 0
