import hashlib, json, pathlib
root=pathlib.Path.cwd()
base=root/'✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️mesh-files'
law=json.loads((base/'🧪️tests/🧫️fixtures/🧩️area-average.json').read_text())
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/area-average-hunk'
for i,row in enumerate(law['cases']):
 w,h,tw,th=(row[k] for k in ('width','height','targetWidth','targetHeight')); actual=(out/('case-'+str(i)+'.raw')).read_bytes(); assert len(actual)==tw*th*4
 area=w*h
 for y in range(th):
  top,bottom=y*h,(y+1)*h
  for x in range(tw):
   left,right=x*w,(x+1)*w; sums=[0,0,0,0]
   for sy in range(top//th,(bottom+th-1)//th):
    dy=min(bottom,(sy+1)*th)-max(top,sy*th)
    for sx in range(left//tw,(right+tw-1)//tw):
     weight=dy*(min(right,(sx+1)*tw)-max(left,sx*tw))
     values=(sx%251,sy%241,(sx*3+sy*5)%256,(sx+sy)%256)
     for c in range(4): sums[c]+=values[c]*weight
   expected=bytes((s+area//2)//area for s in sums)
   at=(y*tw+x)*4
   if actual[at:at+4]!=expected:raise AssertionError((i,x,y,list(actual[at:at+4]),list(expected)))
 print(i,w,h,tw,th,'sha256',hashlib.sha256(actual).hexdigest(),'all pixels match')
