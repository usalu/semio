"""🔏️ May a landing spread a sync program by itself? A running sync replaces itself only by a SEALED copy in the store (`v1/bootstrap/code/<digest>/files/bin`) whose digest is exactly that of the Rust, JSON and Cargo files in its own folder. All ten sealed programs are of 20 to 24 December and known; live is days past them. So a landing of source is harmless as long as no other one appears. Names every sealed program that is not one of the ten and, with --fit [stage], asks native-digest.py (about a minute, reads all of 🧰️framework) whether live, or live with the stage, equals one. Exit 0: nothing new; 1: STOP, a new sealed program or a fit; 2: could not read. Reads only. Usage: python3 -I sealed-programs.py [--fit [stage]]"""
import os,subprocess,sys,time
D="/Users/Shared/semio-store/v1/bootstrap/code/";KNOWN={"ec77f5e27ae2","a645ae1561a5","e13d499a7060","ebd201a76724","004feaaf7b54","76b62181a9df","48ceffa6a7d8","6660f907636b","a895dd8eb621","8c3af72fb2f5"}
try:P=[d for d in os.listdir(D) if os.path.isdir(D+d+"/files/bin")]
except OSError as e:print("the store cannot be read:",e);sys.exit(2)
new=[d for d in P if d[:12] not in KNOWN]
for d in new:print("NEW SEALED PROGRAM",d,time.strftime("%d.%m. %H:%M",time.localtime(os.path.getmtime(D+d+"/files/bin"))),"| no landing below 🧰️framework until the coordinating session has seen it")
r=0
if "--fit" in sys.argv:
    a=sys.argv[sys.argv.index("--fit")+1:];r=subprocess.run([sys.executable,"-I",os.path.expanduser("~/.local/share/semio/unsealed-2026-12-29/native-digest.py"),*(["--overlay","~/.local/share/semio/"+a[0]] if a else [])]).returncode
print(len(P),"sealed programs,",len(new),"new");sys.exit(1 if new or r==1 else 0)
