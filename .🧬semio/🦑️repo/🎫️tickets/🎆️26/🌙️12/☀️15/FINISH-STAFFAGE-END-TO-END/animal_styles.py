exec(open(__file__.replace('animal_styles.py','remaining.py')).read().split("for n in sys.argv")[0])
for n,style,k,ids in [('domestic-cat','aquarell','500',['head','neck','ear-n','ear-f']),('hedgehog','manga','200',[f'{part}-{side}' for part in ('fore','forearm','hind','shank') for side in ('n','f')])]:
 p=get(n)[0].parent/'🎭️styles'/style/'🔣️.json'
 old=json.loads(p.read_text())
 doc=copy.deepcopy(old)
 patches=[]
 for l in doc['rendition']['representations'][k]['geometry'].values():
  for s in l:
   if s['id'] in ids:s['role']='body'
 save()
