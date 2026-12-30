from reportlab.pdfgen.canvas import Canvas
from io import BytesIO
from pathlib import Path
import base64,json,os,subprocess
from PIL import Image
out=BytesIO()
doc=Canvas(out,pagesize=(400,300),invariant=True)
pages=[]
for title,color in [('West elevation',(198,45,24)),('Roof plan',(35,79,158))]:
 doc.setFillColorRGB(*(v/255 for v in color))
 doc.rect(100,75,200,150,fill=1,stroke=0)
 doc.setFillColorRGB(0,0,0)
 doc.setFont('Helvetica',22)
 doc.drawString(40,255,title)
 doc.showPage()
 pages.append(dict(title=title,color=color))
doc.save()
body=out.getvalue()
prefix=Path(os.environ['T'])/'🗑️generated'/'elevations'
subprocess.run(['pdftoppm','-png','-r','72','-',str(prefix)],input=body,check=True)
for i,page in enumerate(pages,1):
 img=Image.open(str(prefix)+'-'+str(i)+'.png')
 assert img.size==(400,300) and tuple(img.convert('RGB').getpixel((200,150)))==page['color']
 assert img.convert('L').crop((35,15,330,56)).getextrema()[0]<50
Path('🧪️tests/pdf-attachment.json').write_text(json.dumps(dict(name="Drawings.pdf",pages=pages,data=base64.b64encode(body).decode()),indent=2)+'\n')
