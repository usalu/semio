import av, hashlib, json, pathlib
root=pathlib.Path(__file__).parent/'🗑️generated'
for name in ['2fps.mp4','2fps.webm','mp4','webm']:
 c=av.open(str(root/name)); s=c.streams.video[0]; frames=[]
 for f in c.decode(s):
  raw=bytes(f.to_rgb().planes[0]);frames.append({'time':round(float(f.pts*f.time_base),6) if f.pts is not None else None,'hash':hashlib.sha256(raw).hexdigest()[:12]})
 print(json.dumps({'file':name,'containerDurationS':None if c.duration is None else c.duration/av.time_base,'streamTimeBase':str(s.time_base),'frames':frames}))
import zipfile
z=zipfile.ZipFile(root/'png-sequence'); png=[]
for n in sorted(n for n in z.namelist() if n.endswith('.png')):
 import io
 f=next(av.open(io.BytesIO(z.read(n))).decode(video=0)).to_rgb(); p=f.planes[0];raw=bytes(p);png.append((f.width,f.height,b''.join(raw[y*p.line_size:y*p.line_size+f.width*3] for y in range(f.height))))
for name in ['mp4','webm']:
 c=av.open(str(root/name));print(name,'frame-to-PNG mean absolute RGB error:')
 for i,f in enumerate(c.decode(video=0)):
  if i>=len(png):break
  f=f.to_rgb();p=f.planes[0];raw=bytes(p); w,h,ref=png[i];data=b''.join(raw[y*p.line_size:y*p.line_size+w*3] for y in range(h));print(i,round(sum(abs(x-y) for x,y in zip(data,ref))/len(ref),3))
for name in ['mp4','webm']:
 c=av.open(str(root/name)); print(name,'nearest PNG indexes')
 for i,f in enumerate(c.decode(video=0)):
  if i>=len(png):break
  f=f.to_rgb();p=f.planes[0];raw=bytes(p);w,h,_=png[i];data=b''.join(raw[y*p.line_size:y*p.line_size+w*3] for y in range(h)); scores=[sum(abs(x-y) for x,y in zip(data,ref))/len(ref) for _,_,ref in png];print(i,min(range(len(scores)),key=scores.__getitem__),round(min(scores),3))
