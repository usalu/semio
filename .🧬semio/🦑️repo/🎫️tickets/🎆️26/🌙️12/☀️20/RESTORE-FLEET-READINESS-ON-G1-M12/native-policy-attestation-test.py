"""🧪 Exercise actual offline preflight and synthetic owner-digest decisions."""
from pathlib import Path
from tempfile import TemporaryDirectory
import copy,hashlib,json,re,runpy,subprocess
HERE=Path(__file__).parent;PRE=runpy.run_path(str(HERE/'fleet-cli-policy-preflight.py')); cases=json.loads((HERE/'native-policy-attestation.cases.json').read_text())['cases']
def enc(obj):return json.dumps(obj,separators=(',',':'),ensure_ascii=False).encode()
def sha(data):return hashlib.sha256(data).hexdigest()
def valid(row):
 return isinstance(row,dict) and set(row)=={'version','binarySha256','sourceCutSha256','nativeSourceDigest','policies'} and row['version']==1 and all(isinstance(row[k],str) and re.fullmatch('[0-9a-f]{64}',row[k]) for k in ('binarySha256','sourceCutSha256','nativeSourceDigest')) and isinstance(row['policies'],dict) and set(row['policies'])=={'roster','workerObservation','workerFleet','workerSummary'} and all(isinstance(v,str) and re.fullmatch('[0-9a-f]{64}',v) for v in row['policies'].values())
def decide(expected,evidence,artifact_ok):return valid(expected) and valid(evidence) and artifact_ok and expected==evidence
roster={'description':'roster '*22,'policy':{'roster':{'deadlineMilliseconds':15000}},'tag':'good'}
worker={'description':'worker '*22,'definitions':{'WorkerReadPolicy':{'const':{'maximumEntries':2048,'maximumOrigins':512,'maximumStatusBytes':262144,'maximumTimingsBytes':2097152,'originMilliseconds':1500,'parallelism':8,'recentHours':12}}},'tag':'good'}
authors={'roster':enc(roster),'workerRead':enc(worker)};rows=[]
with TemporaryDirectory(prefix='policy-attest-',dir=HERE/'🗑️generated') as d:
 root=Path(d)
 for i,case in enumerate(cases):
  mode=case['mode']; w=copy.deepcopy(worker); changed=copy.deepcopy(worker)
  if mode=='positive-drift':w['definitions']['WorkerReadPolicy']['const']['originMilliseconds']=1501
  if mode=='same-size-other':w['tag']='evil'
  if mode=='duplicate-divergent':changed['definitions']['WorkerReadPolicy']['const']['originMilliseconds']=1501
  docs=[authors['roster'],enc(w)] if mode=='missing-worker' else [authors['roster'],enc(w),enc(w),enc(changed) if mode=='duplicate-divergent' else enc(w)]
  if mode=='missing-worker':docs=docs[:1]
  binary=b'\0'*4096+b'\0'.join(docs);file=root/(str(i)+'.bin');file.write_bytes(binary)
  expected={'version':1,'binarySha256':sha(binary),'sourceCutSha256':'a'*64,'nativeSourceDigest':'c'*64,'policies':{'roster':sha(authors['roster']),'workerObservation':sha(authors['workerRead']),'workerFleet':sha(authors['workerRead']),'workerSummary':sha(authors['workerRead'])}}
  evidence=copy.deepcopy(expected);gate=copy.deepcopy(expected)
  if mode=='wrong-binary':expected['binarySha256']='0'*64
  if mode=='wrong-cut':evidence['sourceCutSha256']='b'*64
  if mode=='wrong-native-source':evidence['nativeSourceDigest']='d'*64
  if mode=='wrong-owner':evidence['policies']['workerFleet']='0'*64
  if mode=='missing-owner':del evidence['policies']['workerFleet']
  if mode=='malformed-owner':evidence['policies']['workerFleet']='X'*64
  if mode=='gate-stale':expected['policies']['workerFleet']='0'*64
  if mode=='gate-no-evidence':del gate['policies']
  if mode=='gate-forged-ok':gate={'version':1,'ok':True,'binarySha256':expected['binarySha256']}
  try:scanned=PRE['read_candidate'](file,authors,expected['binarySha256']);artifact_ok=scanned['pass']
  except ValueError:artifact_ok=False
  result=(valid(expected) and valid(gate) and gate==expected) if mode.startswith('gate-') else decide(expected,evidence,artifact_ok);assert result==case['expected'],(case['name'],result)
  rows.append({'file':file.name,'expected':expected,'evidence':evidence,'gate':gate})
 plan=root/'plan.json';plan.write_text(json.dumps({'authors':{k:v.decode() for k,v in authors.items()},'rows':rows}))
 subprocess.run(['repo','tools','exec','--light','node','--',str(HERE/'native-policy-attestation-oracle.cjs'),str(plan)],check=True,timeout=20)
print(json.dumps({'pythonScannerCases':len(cases),'allMatched':True}),flush=True)
