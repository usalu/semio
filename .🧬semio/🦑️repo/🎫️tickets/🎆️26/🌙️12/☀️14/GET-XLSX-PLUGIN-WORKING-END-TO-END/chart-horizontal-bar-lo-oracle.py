"""Compare clustered series ordering with a LibreOffice-rendered workbook."""
from pathlib import Path
from subprocess import run
from openpyxl import load_workbook
import pypdfium2

root=Path(__file__).resolve().parents[7]
here=Path(__file__).resolve().parent
fixtures=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
out=here/'🗑️generated/bar-multi'
w=load_workbook(fixtures/'horizontal-bar-multi.xlsx');chart=w.active._charts[0];chart.width=18;chart.height=12
for series,color in zip(chart.ser,['0000FF','FF0000']):series.graphicalProperties.solidFill=color
source=out/'lo-order.xlsx';w.save(source)
run(['soffice',f'-env:UserInstallation={(out/"profile-independent").as_uri()}','--headless','--convert-to','pdf','--outdir',str(out),str(source)],check=True,capture_output=True)
pdf=pypdfium2.PdfDocument(out/'lo-order.pdf');image=pdf[0].render(scale=2).to_pil().convert('RGB')
def bands(kind):
    rows=[]
    for y in range(image.height):
        n=sum(1 for r,g,b in (image.getpixel((x,y)) for x in range(image.width)) if ((b>200 and r<40 and g<40) if kind=='blue' else (r>200 and b<40 and g<40)))
        if n>15: rows.append(y)
    groups=[]
    for y in rows:
        if not groups or y>groups[-1][-1]+1:groups.append([y])
        else:groups[-1].append(y)
    return [(g[0],g[-1]) for g in groups]
blue,red=bands('blue'),bands('red')
assert len(blue)==len(red)==3,(blue,red)
assert all(r[1]<b[0] for r,b in zip(red,blue)),(blue,red)
print('LibreOffice/PDF independently confirmed first series below second in each category')
