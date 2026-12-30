import pathlib,sys
import pymupdf
from pypdf import PdfReader,PdfWriter
from pypdf.generic import NameObject,ArrayObject,NumberObject,TextStringObject
root=pathlib.Path(sys.argv[1]);root.mkdir(parents=True,exist_ok=True)
source=root/'source.pdf';selected=root/'selected-empty.pdf';cleared=root/'clear.pdf'
doc=pymupdf.open();page=doc.new_page(width=240,height=160);w=pymupdf.Widget();w.field_name='place';w.field_type=pymupdf.PDF_WIDGET_TYPE_COMBOBOX;w.rect=pymupdf.Rect(20,20,200,45);w.choice_values=['','X'];w.field_value='X';w.text_fontsize=10;page.add_widget(w);doc.save(source);doc.close()
def write(path,select):
 writer=PdfWriter(clone_from=source);field=writer.get_fields()['place'].indirect_reference.get_object()
 if select:field[NameObject('/V')]=TextStringObject('');field[NameObject('/I')]=ArrayObject([NumberObject(0)])
 else:field.pop('/V',None);field.pop('/I',None)
 with path.open('wb') as out:writer.write(out)
write(selected,True);write(cleared,False)
for path,select in [(selected,True),(cleared,False)]:
 reader=PdfReader(path);field=reader.get_fields()['place'].indirect_reference.get_object();assert list(field['/Opt'])==['','X'];assert ('/V' in field)==select
 if select:assert field['/V']=='' and list(field['/I'])==[0]
 else:assert '/I' not in field
 doc=pymupdf.open(path);page=doc[0];widget=next(page.widgets());assert widget.choice_values==['','X'];kind,val=doc.xref_get_key(widget.xref,'V');assert (kind=='string' and val=='') if select else kind=='null';doc.close()
print('pypdf and PyMuPDF COS agree: /V empty string is distinct from absent /V')
