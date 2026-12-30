from pathlib import Path
import os,subprocess,time
try: os.nice(10)
except (AttributeError,OSError): pass
command=["repo","tools","exec","--light","git","--","cat-file","--batch-all-objects","--batch-check=%(objecttype) %(objectsize)"]
start=time.monotonic();total=count=whole=maximum=0
proc=subprocess.Popen(command,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
for line in proc.stdout:
 fields=line.split()
 if len(fields)!=2 or not fields[1].isdigit(): continue
 total+=1;size=int(fields[1])
 if fields[0]=="blob" and size>16777216: count+=1;whole+=size;maximum=max(maximum,size)
code=proc.wait();elapsed=time.monotonic()-start
report=Path(__file__).parent/"packed-oversize-inventory.md"
report.write_text("# Oversize Git Blob Inventory\n\nRead-only metadata inventory of the current object listing. It does not read blob contents or prove the object set stayed fixed.\n\nObjects: "+str(total)+"; blobs above 16 MiB: "+str(count)+"; declared bytes: "+str(whole)+"; largest: "+str(maximum)+"; exit: "+str(code)+"; seconds: "+str(round(elapsed,1))+".\n")
print("objects",total,"large blobs",count,"bytes",whole,"maximum",maximum,"exit",code,flush=True)
