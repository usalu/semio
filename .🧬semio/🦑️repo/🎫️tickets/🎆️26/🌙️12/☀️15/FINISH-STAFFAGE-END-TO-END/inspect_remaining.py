import json,sys,pathlib,re
P=pathlib.Path
T=P(__file__).parent
def get(n):
 p=next(P('🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog').glob('*/*'+n+'/🔣️.json'))
 return p,json.loads(p.read_text())['asset']
def issues(n):return json.loads((T/'🗑️generated'/(n+'.json')).read_text())
if __name__=='__main__':
 for n in sys.argv[1:]:
  p,a=get(n)
  print(n,list(a['volumes']['500']))
  for k,v in a['volumes']['500'].items():print(k,str(v)[:300])
