"""🏷️ taxonomy-rule.ts over live in the form gaps-watch.sh reads. Usage: python3 -I taxonomy-gaps.py"""
import os,subprocess,sys,time
C=os.path.dirname(os.path.abspath(__file__));r=subprocess.run(["bun",C+"/taxonomy-rule.ts"],capture_output=True,text=True,timeout=60);L=[l[7:] for l in r.stdout.split("\n") if l.startswith("BROKEN ")]
if r.returncode>1:sys.exit("could not judge: "+r.stderr[-200:]) 
print(time.strftime("%T"),"taxonomy,",len(L),"gaps in",len(L));[print(time.strftime("%d %H:%M"),"tax |",l) for l in L];sys.exit(bool(L))
