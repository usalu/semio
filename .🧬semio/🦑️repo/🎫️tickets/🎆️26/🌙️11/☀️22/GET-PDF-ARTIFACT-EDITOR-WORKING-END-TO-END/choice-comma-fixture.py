import pathlib, sys
import pymupdf
from pypdf import PdfReader
root=pathlib.Path(sys.argv[1]);root.mkdir(parents=True,exist_ok=True)
source=root/'choice-comma.pdf';selected=root/'choice-comma-selected.pdf'
doc=pymupdf.open();page=doc.new_page(width=240,height=160)
w=pymupdf.Widget();w.field_name='place';w.field_type=pymupdf.PDF_WIDGET_TYPE_COMBOBOX;w.rect=pymupdf.Rect(20,20,200,45);w.choice_values=['CH','New York, NY',' zone '];w.field_value='CH';w.text_fontsize=10;page.add_widget(w);doc.save(source);doc.close()
r=PdfReader(source);assert list(r.get_fields()['place']['/Opt'])==['CH','New York, NY',' zone ']
doc=pymupdf.open(source);page=doc[0];widget=next(page.widgets());assert widget.choice_values==['CH','New York, NY',' zone '];widget.field_value='New York, NY';widget.update();doc.save(selected);doc.close()
r=PdfReader(selected);assert r.get_fields()['place']['/V']=='New York, NY'
doc=pymupdf.open(selected);page=doc[0];w=next(page.widgets());assert w.field_value=='New York, NY';assert w.choice_values==['CH','New York, NY',' zone '];doc.close()
print('pypdf and PyMuPDF agree on exact comma-bearing choice and saved value')
