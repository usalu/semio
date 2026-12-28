"""🛫️ Three quick checks of the live tree before a landing starts (tools, library imports, Cargo workspaces), because every one of them has stopped a landing after an hour that could have been seen in seconds.
Usage, from the checkout root: python3 -I land-preflight.py    exit 0 = clean"""
import glob,os,subprocess,sys
H=os.path.dirname(os.path.abspath(__file__));R=os.getcwd()
B=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")),key=os.path.getmtime)[-1]
C="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🧩️change-group/🧰️tool-check/📜️script.ts"
P={"tools":[B,C,"--root",R,"--language=en","--live"],"library":[sys.executable,"-I",H+"/library-gaps.py","4"],"cargo":[sys.executable,"-I",H+"/cargo-gaps.py"]}
runs={name:subprocess.Popen(command,stdout=subprocess.PIPE,stderr=subprocess.STDOUT) for name,command in P.items()}
bad=0
for name,run in runs.items():
    try: text=run.communicate(timeout=150)[0].decode("utf8","replace").strip()
    except subprocess.TimeoutExpired: run.kill();text="no answer within 150 s"
    ok=run.returncode==0;bad+=not ok
    print(f"{name}: {'clean' if ok else 'NOT CLEAN'}"+("" if ok else "\n  "+"\n  ".join(text.split("\n")[-6:])))
sys.exit(1 if bad else 0)
