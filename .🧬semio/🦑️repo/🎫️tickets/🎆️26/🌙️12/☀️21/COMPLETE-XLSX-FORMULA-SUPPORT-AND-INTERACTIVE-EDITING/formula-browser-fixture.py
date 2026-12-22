"""📗️ Create a local workbook for the spreadsheet browser journey."""
import sys
from openpyxl import Workbook

workbook = Workbook()
workbook.active.title = 'Formula'
workbook.save(sys.argv[1])
