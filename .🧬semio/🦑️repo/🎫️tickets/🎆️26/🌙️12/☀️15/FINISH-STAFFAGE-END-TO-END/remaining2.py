exec(open(__file__.replace('remaining2.py','remaining.py')).read().split("for n in sys.argv")[0])
for n in sys.argv[1:]:
 p,a=get(n)
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 a=doc['asset']
 patches=[]
 V=a['volumes']
 g=a['representations']['500']['geometry']
 if n=='tilt-window':
  g['elevation'][1].update(h=.05)
  g['elevation'][0].update(y=0,h=1.199)
 for s in V['500']['body']:
  id=s['id']
  if n=='mallard-duck' and 'blade-' in id:
   for b in s['sections']:b['rx']=.0015
   if 'primary-blade-5' in id:s['sections'].pop(0)
  if n=='herring-gull' and ('secondary-' in id or 'web' in id or 'propatagium' in id):
   ss=s['sections']
   if 'secondary-' in id:ss[2]['ry']=max(ss[2]['ry'],.0375)
   else:
    for b,x in zip(ss,[.0009,.00115,.0009]):b['rx']=x
    if 'web' in id:ss[1]['ry']=.0375
 save()
