"""🧪 Exercise bookmark expansion reader proof and negative controls."""
import importlib.util, pathlib, sys
s=importlib.util.spec_from_file_location('bookmark', pathlib.Path(__file__).with_name('bookmark-expansion-oracle.py')); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
d=pathlib.Path(sys.argv[1]); d.mkdir(parents=True,exist_ok=True)
for case in ('closed','leaf'):
 for nested in (False,True):
  path=d / (case + '-' + str(nested) + '.pdf'); m.create(path, case, nested); m.check(path, case, nested)
  try: m.check(path, case, not nested)
  except (AssertionError, KeyError): pass
  else: raise AssertionError('wrong state accepted')
try: m.check(d/'leaf-True.pdf','closed',True)
except (AssertionError, KeyError): pass
else: raise AssertionError('wrong parent state accepted')
from pypdf import PdfWriter
w=PdfWriter(); w.add_blank_page(width=200,height=300)
parent=w.add_outline_item(title='Parent',page_number=0,is_open=True)
w.add_outline_item(title='Prior',page_number=0,parent=parent); w.add_outline_item(title='Nested',page_number=0,parent=parent)
wrong=d/'closed-incorrectly-open.pdf'
with open(wrong,'wb') as output: w.write(output)
try: m.check(wrong,'closed',True)
except (AssertionError, KeyError): pass
else: raise AssertionError('closed parent expansion regression accepted')
print('bookmark source, nested and negative controls passed')
