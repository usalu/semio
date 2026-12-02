"""🖼️ Inspect a group's contact sheets and retain its measured asset report."""
import json,re,subprocess,sys
from pathlib import Path
ticket=Path(__file__).resolve().parents[1]
chunk=sys.argv[1]
review=ticket/'🗑️generated'/'futuristic'/('review-'+chunk)
catalog=Path('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog')
paths=next(c['assets'] for c in json.loads((ticket/'🗂️queue.json').read_text())['chunks'] if c['id']==chunk)
groups={}
rows=['# Futuristic '+chunk,'','Each figure was inspected in elevation, front, plan and opposing axonometric views. The default clip was sampled at 0.35 seconds at 1:100. The other three scales use the default pose. Shape and solid counts run from 1:50 to 1:500.','','| Asset | Depiction | Shapes per view | Solids | Rest deviation | Posed deviation | 2D–3D edge deviation | Realistic drawing deviation |','|---|---|---|---|---:|---:|---:|---:|']
for path in paths:
 slug=path.split('/')[-1]
 r=json.loads((catalog/path/'🎭️styles'/'futuristic'/'🔣️.json').read_text())['rendition']
 logs=[]; pics=[];shapes=[];solids=[]
 for k in ('50','100','200','500'):
  log=review/(slug+'-'+k+'.txt')
  if not log.exists():continue
  t=log.read_text()
  assert 'volume validators: ok' in t,(slug,k,t[:400])
  if sys.argv[2] in ('report','clean'):
   assert 'validateRendition: ok' in t,(slug,k,t[:400])
  png=Path(re.search(r'written (.*?\.png)',t)[1])
  assert 'ENVELOPE!' not in t and 'DRIFT!' not in t,(slug,k,t)
  assert png.parent==review.parent
  logs.append(t);pics.append([k,str(png)])
  shapes.append('/'.join(str(len(r['representations'][k]['geometry'][v])) for v in ('elevation','front','plan')) if k in r['representations'] else 'volume only')
  solids.append(str(len(r['volumes'][k]['body'])))
 if not logs:continue
 groups[slug]=pics
 maxima=[]
 for key,pattern in [('3D envelope rest','dev ([0-9.]+)'),('3D envelope pose','dev ([0-9.]+)'),('silhouette ','edge deviation ([0-9.]+)'),('silhouette ','vs realistic 2D ([0-9.]+)')]:
  maxima.append(max(float(n) for t in logs for line in t.splitlines() if line.startswith(key) for n in re.findall(pattern,line)))
 print(slug,len(logs),maxima)
 rows.append('| '+' | '.join([slug,r['provenance']['notes']['en'],', '.join(shapes),', '.join(solids),*[f'{n:.1f}%' for n in maxima]])+' |')
if sys.argv[2]=='report':
 assert all(len(groups.get(path.split('/')[-1],[]))==4 for path in paths)
 report=ticket/'🧾️futuristic'/(chunk+'.md')
 if report.exists():report.read_text()
 report.write_text('\n'.join(rows)+'\n')
elif sys.argv[2]=='clean':
 assert (ticket/'🧾️futuristic'/(chunk+'.md')).exists()
 for slug,pics in groups.items():
  for k,file in pics:
   png=Path(file)
   for f in (png,png.with_suffix('.html'),review/(slug+'-'+k+'.txt')):f.unlink(missing_ok=True)
 (review/'overview.jpg').unlink(missing_ok=True)
 review.rmdir()
else:
 script='''from PIL import Image,ImageDraw
import json,sys
groups=json.loads(sys.argv[1])
out=Image.new("RGB",(960,220*len(groups)),"white")
for row,(slug,entries) in enumerate(groups.items()):
 for idx,(scale,file) in enumerate(entries):
  img=Image.open(file).convert("RGB");img.thumbnail((236,190));x=240*idx;y=220*row;out.paste(img,(x,y+20));ImageDraw.Draw(out).text((x+3,y),slug+" "+str(scale),fill="black")
out.save(sys.argv[2])'''
 subprocess.run([str(Path.home()/'.cache/codex-runtimes/codex-primary-runtime/dependencies/python/bin/python3'),'-B','-c',script,json.dumps(groups),str(review/'overview.jpg')],check=True)
