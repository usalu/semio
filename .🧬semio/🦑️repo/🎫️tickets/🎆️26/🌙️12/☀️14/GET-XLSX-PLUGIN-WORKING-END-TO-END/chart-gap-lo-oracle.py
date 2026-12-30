"""Compare default single-series bar gaps to LibreOffice output."""
from json import loads
from pathlib import Path
from subprocess import run
from openpyxl import load_workbook
import pypdfium2

root=Path(__file__).resolve().parents[7]
here=Path(__file__).resolve().parent
fixtures=root/'✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/👁️viewer/🧪️tests/🧫️fixtures'
spec=loads((fixtures/'chart-gap-width.json').read_text());out=here/'🗑️generated/gap'
for kind,name in [('bar','horizontal-bar.xlsx'),('column','column-categories.xlsx')]:
    w=load_workbook(fixtures/name);chart=w.active._charts[0];chart.ser=chart.ser[:1];chart.gapWidth=spec['gapPercent'];chart.width=18;chart.height=12;chart.legend=None;chart.ser[0].graphicalProperties.solidFill='0000FF'
    source=out/f'{kind}-gap.xlsx';w.save(source)
    loaded=load_workbook(source).active._charts[0];assert loaded.gapWidth==spec['gapPercent']
    run(['soffice',f'-env:UserInstallation={(out/f"profile-{kind}").as_uri()}','--headless','--convert-to','pdf','--outdir',str(out),str(source)],check=True,capture_output=True)
    pdf=pypdfium2.PdfDocument(out/f'{kind}-gap.pdf');image=pdf[0].render(scale=2).to_pil().convert('RGB')
    rows=[];major=image.height if kind=='bar' else image.width;minor=image.width if kind=='bar' else image.height
    for coordinate in range(major):
        n=sum(1 for r,g,b in (image.getpixel((other,coordinate) if kind=='bar' else (coordinate,other)) for other in range(minor)) if b>200 and r<40 and g<40)
        if n>15:rows.append(coordinate)
    groups=[]
    for value in rows:
        if not groups or value>groups[-1][-1]+1:groups.append([value])
        else:groups[-1].append(value)
    assert len(groups)>=(3 if kind=='bar' else 2),(kind,[(g[0],g[-1]) for g in groups])
    centers=[(g[0]+g[-1])/2 for g in groups]
    ratio=(sum(len(g) for g in groups)/len(groups))/(centers[1]-centers[0])
    assert abs(ratio-spec['singleRatio'])<0.02,(kind,ratio)
    print(f'LibreOffice {kind} bar width/slot ratio {ratio:.4f} matches {spec["singleRatio"]:.2f}')
