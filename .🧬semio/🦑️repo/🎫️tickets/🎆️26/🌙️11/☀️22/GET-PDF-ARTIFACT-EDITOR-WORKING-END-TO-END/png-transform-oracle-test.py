import importlib.util,tempfile
from pathlib import Path
import pymupdf
s=importlib.util.spec_from_file_location('transform',Path(__file__).with_name('png-transform-oracle.py'));m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
with tempfile.TemporaryDirectory(dir=Path(__file__).parent/'🗑️generated') as d:
 p=Path(d);source=p/'source.pdf';m.fixture(source);m.saved(source,source);assert m.saved(source,source,True)["metadataEqual"]
 with pymupdf.open(source) as doc:doc[0].get_pixmap(matrix=pymupdf.Matrix(150/72,150/72),alpha=False).save(p/'ok.png')
 m.png(p/'ok.png')
 bad=pymupdf.open();page=bad.new_page(width=200,height=160);page.draw_rect((0,0,200,160),color=(1,0,0),fill=(1,0,0));page.get_pixmap(matrix=pymupdf.Matrix(150/72,150/72),alpha=False).save(p/'bad.png');bad.save(p/'bad.pdf');bad.close()
 for fn in (lambda:m.png(p/'bad.png'),lambda:m.saved(source,p/'bad.pdf')):
  try:fn()
  except AssertionError:continue
  raise AssertionError('bad control passed')
print('pypdf and MuPDF source, unchanged state, PNG and bad controls passed')
