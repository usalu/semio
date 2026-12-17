exec(open(__file__.replace('brush.py','remaining.py')).read().split("for n in sys.argv")[0])
p,a=get('red-squirrel')
old=json.loads(p.read_text())
doc=copy.deepcopy(old)
patches=[]
for s in doc['asset']['representations']['500']['geometry']['plan']:
 if s['id']=='tail-4':s['sections'][2]['rx']=float(sys.argv[1])
save()
