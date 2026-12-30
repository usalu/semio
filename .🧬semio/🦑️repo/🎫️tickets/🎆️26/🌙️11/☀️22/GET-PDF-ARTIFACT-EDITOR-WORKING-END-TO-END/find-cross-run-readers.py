import io, json
from pypdf import PdfWriter, PdfReader
from pypdf.generic import DecodedStreamObject, DictionaryObject, NameObject, ContentStream
import fitz

def sample(middle):
 writer=PdfWriter();page=writer.add_blank_page(width=400,height=200)
 font=DictionaryObject({NameObject('/Type'):NameObject('/Font'),NameObject('/Subtype'):NameObject('/Type1'),NameObject('/BaseFont'):NameObject('/Helvetica')})
 page[NameObject('/Resources')]=DictionaryObject({NameObject('/Font'):DictionaryObject({NameObject('/F1'):writer._add_object(font)})})
 stream=DecodedStreamObject();stream.set_data(b'BT /F1 14 Tf 40 150 Td (hel) Tj '+middle+b' (lo) Tj ET')
 page[NameObject('/Contents')]=writer._add_object(stream);buffer=io.BytesIO();writer.write(buffer);data=buffer.getvalue()
 reader=PdfReader(io.BytesIO(data));ops=ContentStream(reader.pages[0].get_contents(),reader).operations
 tokens=[op.decode('ascii') for _,op in ops];strings=[str(args[0]) for args,op in ops if op==b'Tj'];assert strings==['hel','lo']
 doc=fitz.open(stream=data,filetype='pdf');page=doc[0];chars=[c for block in page.get_text('rawdict')['blocks'] if block['type']==0 for line in block['lines'] for span in line['spans'] for c in span['chars']]
 return dict(tokens=tokens,text=page.get_text().strip(),matches=[list(r) for r in page.search_for('hello')],chars=[{'c':c['c'],'bbox':list(c['bbox'])} for c in chars])
adjacent=sample(b'');colored=sample(b'1 0 0 rg');moved=sample(b'0 -50 Td')
assert adjacent['text']=='hello' and len(adjacent['matches'])==1
assert colored['text']=='hello' and len(colored['matches'])==1
assert moved['text']=='hel\nlo' and not moved['matches']
for value in (adjacent,colored):
 chars=value['chars'];assert ''.join(c['c'] for c in chars)=='hello';assert abs(chars[2]['bbox'][2]-chars[3]['bbox'][0])<0.01
assert adjacent['tokens'].count('Tj')==2 and adjacent['tokens'].index('Tj')+1==len(adjacent['tokens'])-2
assert 'rg' in colored['tokens'] and colored['tokens'].index('rg')>colored['tokens'].index('Tj')
print(json.dumps({'pypdf':__import__('pypdf').__version__,'pymupdf':fitz.VersionBind,'cases':{'adjacent':adjacent,'color':colored,'moved':moved}}))
