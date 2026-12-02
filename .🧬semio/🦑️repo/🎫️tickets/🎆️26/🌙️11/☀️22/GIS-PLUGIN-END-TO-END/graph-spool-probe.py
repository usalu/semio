import hashlib,json,os,signal,subprocess,sys,time
from pathlib import Path
here=Path(__file__).parent.resolve(); f=json.loads((here/'graph-spool-fixture.json').read_text()); output=here/'🗑️generated'/'spool-probe';output.mkdir(parents=True,exist_ok=True)
if os.environ.get('SPOOL_SKEW')=='1': f['targetsPerProject']*=f['projects'];f['projects']=1
bun=os.environ['SEMIO_PROBE_BUN'];results=[]
for mode in ('baseline','per-project'):
 folder=output/mode;folder.mkdir(exist_ok=True);target=folder/'graph.json';target.unlink(missing_ok=True)
 child=subprocess.Popen([bun,str(here/'graph-spool-probe.mjs'),mode,str(folder)],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,start_new_session=True)
 peak=0;started=time.monotonic()
 while child.poll() is None:
  value=subprocess.run(['ps','-o','rss=','-p',str(child.pid)],capture_output=True,text=True).stdout.strip()
  if value.isdigit():peak=max(peak,int(value)*1024)
  if peak>f['maxRssBytes'] or time.monotonic()-started>f['timeoutSeconds']:
   os.killpg(child.pid,signal.SIGKILL);child.wait();raise RuntimeError('probe bound exceeded: '+mode)
  time.sleep(0.02)
 stdout,stderr=child.communicate();assert child.returncode==0,stderr
 result=json.loads(stdout);result['externalPeak']=peak;assert result['peak']<=f['maxRssBytes'];assert result['bytes']<=f['maxOutputBytes'];results.append(result)
left=(output/'baseline'/'graph.json').read_bytes();right=(output/'per-project'/'graph.json').read_bytes();assert left==right
parsed=json.loads(left);assert len(parsed['projects'])==f['projects'];assert len(parsed['projects']['p0']['targets']['t0']['inputs'])==f['inputsPerTarget']
print(json.dumps({'results':results,'sha256':hashlib.sha256(left).hexdigest(),'independentPythonParse':True}))
