import pathlib,sys
import pymupdf
from pypdf import PdfReader,PdfWriter
from pypdf.generic import NameObject,ArrayObject,NumberObject
root=pathlib.Path(sys.argv[1]);root.mkdir(parents=True,exist_ok=True)
source=root/'selected.pdf';marked=root/'selected-index.pdf';stale=root/'stale.pdf';fresh=root/'cleared-draft.pdf';cleared=root/'cleared.pdf'
doc=pymupdf.open();page=doc.new_page(width=240,height=160);w=pymupdf.Widget();w.field_name='place';w.field_type=pymupdf.PDF_WIDGET_TYPE_COMBOBOX;w.rect=pymupdf.Rect(20,20,200,45);w.choice_values=['CH','New York, NY'];w.field_value='New York, NY';w.text_fontsize=10;page.add_widget(w);doc.save(source);doc.close()
def change(src,dst,selected_index,delete_value):
 writer=PdfWriter(clone_from=src);field=writer.get_fields()['place'].indirect_reference.get_object()
 if selected_index:field[NameObject('/I')]=ArrayObject([NumberObject(1)])
 else:field.pop('/I',None)
 if delete_value:field.pop('/V',None)
 with dst.open('wb') as out:writer.write(out)
change(source,marked,True,False);change(marked,stale,False,True)
doc=pymupdf.open(marked);page=doc[0];w=next(page.widgets());w.field_value='';w.update();doc.save(fresh);doc.close();change(fresh,cleared,False,True)
def inspect(path):
 r=PdfReader(path);field=r.get_fields()['place'].indirect_reference.get_object();page=r.pages[0];widget=page['/Annots'][0].get_object();form=widget['/AP']['/N'].get_object();assert '/I' not in field and '/V' not in field
 doc=pymupdf.open(path);page=doc[0];widget=next(page.widgets());pix=page.get_pixmap(clip=widget.rect,alpha=False);value=widget.field_value;data=form.get_data();doc.close();return value,data,pix.samples
stale_value,stale_ap,stale_pixels=inspect(stale);clear_value,clear_ap,clear_pixels=inspect(cleared);assert stale_value in ('',None) and clear_value in ('',None);assert stale_ap!=clear_ap and stale_pixels!=clear_pixels
print('pypdf and PyMuPDF: both values cleared and /I absent, but stale vs regenerated /AP render differently')
