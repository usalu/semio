from pathlib import Path
import os,subprocess,time
try: os.nice(10)
except (AttributeError,OSError): pass
command=["repo","tools","exec","--light","git","--","cat-file","--batch-all-objects","--batch-check=%(objecttype) %(objectsize)"]
lower=int(os.getenv("SEMIO_GIT_MIN_BYTES","4096")); upper=int(os.getenv("SEMIO_GIT_MAX_BYTES","131072")); assert 0<lower<=upper
started=time.monotonic(); total=eligible=0
proc=subprocess.Popen(command,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
try:
 for line in proc.stdout:
  fields=line.split()
  if len(fields)!=2 or not fields[1].isdigit(): continue
  total+=1
  if fields[0]=="blob" and lower<=int(fields[1])<=upper: eligible+=1
  if total>=250000 or time.monotonic()-started>=30: break
finally:
 proc.terminate()
 try: proc.wait(timeout=5)
 except subprocess.TimeoutExpired: proc.kill();proc.wait()
elapsed=time.monotonic()-started
report=Path(__file__).parent/("packed-candidate-estimate.md" if (lower,upper)==(4096,131072) else "packed-large-estimate.md" if (lower,upper)==(131073,2097152) else "packed-huge-estimate.md")
report.write_text("# Bounded Packed Object Estimate\n\nRead-only metadata sample, stopped after the count or time bound. No object contents were read. The size band is heuristic and cannot exclude larger or smaller historical versions.\n\nObjects: "+str(total)+"; blobs in selected byte band "+str(lower)+"–"+str(upper)+": "+str(eligible)+"; seconds: "+str(round(elapsed,1))+".\n")
print("objects",total,"eligible",eligible,"seconds",round(elapsed,1))
