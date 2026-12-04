"""🎯 Compare original affected argv against normalized changes through the compiled planner."""
import json,subprocess,sys
from pathlib import Path
ticket=Path(__file__).resolve().parent
root=next(p for p in ticket.parents if (p/'Cargo.toml').is_file())
build=next(root.glob('🧰*/🛍*/🦑*/🔨*/📚*/🏗*build'))
fixture=json.loads(next(build.glob('🧮*/🗓*/🧪*/🔣️.json')).read_text())
cases=json.loads(next(build.glob('🧭*/🏃*/🧪*/affected.json')).read_text())
policy=json.loads(next(build.glob('🕸*/🔍*/📡*/🔣️.json')).read_text())['definitions']['Worker']['const']
binary=Path(sys.argv[1]).resolve()
graph=fixture['graph']
count=0
def project(operation,selection,args):
 global count
 count+=1
 request={'selection':selection,'args':args,'excludeDependencies':False,'projectOrder':list(graph['projects']),'targetOrder':['test','watch','locked','compile','lint-css','lint-js','check','loop-a','loop-b']}
 envelope={'version':1,'operation':operation,'graph':graph,'request':request}
 return subprocess.run([binary,policy['argument']],input=json.dumps(envelope).encode(),capture_output=True,timeout=5)
for row in cases['accepted']+cases['refused']:
 raw={'operation':'affected-argv','argv':row['argv']}
 if 'observedFiles' in row:raw['observedFiles']=row['observedFiles']
 for operation in ['task-execution-plan','dry-run']:
  actual=project(operation,raw,[])
  if 'requested' not in row:
   assert actual.returncode!=0 and not actual.stdout,(row,actual);continue
  norm={'operation':'affected','files':row['files'],'all':row.get('all',False),'exclude':row.get('exclude',[]),'targets':row['targets']}
  previous=project(operation,norm,row.get('args',[]))
  assert previous.returncode==0,(row,previous)
  assert actual.returncode==0,(row,actual)
  a=json.loads(actual.stdout);b=json.loads(previous.stdout)
  if operation=='task-execution-plan':
   assert a['execution'].pop('forwarded')==row.get('args',[]) and a['execution']['requested']==row['requested']
  assert a==b,(row,a,b)
print(count,'affected wire observations')
