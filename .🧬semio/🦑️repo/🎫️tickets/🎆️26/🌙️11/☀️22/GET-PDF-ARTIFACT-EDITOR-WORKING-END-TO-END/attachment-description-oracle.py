import pathlib,sys
import pymupdf
from pypdf import PdfReader
root=pathlib.Path(sys.argv[1]);root.mkdir(parents=True,exist_ok=True)
full='é'*300+'-TAIL';visible='é'*254+'…'
assert len(full.encode())>512 and len(visible.encode())<=512 and full!=visible
for name,description in [('source.pdf',full),('clipped.pdf',visible)]:
 doc=pymupdf.open();doc.new_page();doc.embfile_add('report.bin',b'\x00\xffbinary',filename='report.bin',desc=description);doc.save(root/name);doc.close()
 mu=pymupdf.open(root/name);assert mu.embfile_names()==['report.bin'];assert mu.embfile_info('report.bin')['description']==description;assert mu.embfile_get('report.bin')==b'\x00\xffbinary';mu.close()
 reader=PdfReader(root/name);names=reader.trailer['/Root']['/Names']['/EmbeddedFiles']['/Names'];spec=names[1].get_object();assert spec['/Desc']==description and reader.attachments['report.bin']==[b'\x00\xffbinary']
assert not visible.endswith('-TAIL')
print('pypdf and PyMuPDF preserve full UTF-8 description; clipped control loses suffix while retaining attachment bytes')
