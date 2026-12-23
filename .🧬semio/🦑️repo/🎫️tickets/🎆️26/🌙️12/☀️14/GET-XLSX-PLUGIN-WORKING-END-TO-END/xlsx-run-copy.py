"""Puts the served files of the features-large stage over the frozen browser copy and lists the imports that do not resolve."""
import json, os, shutil, subprocess, sys, re
F="/private/tmp/claude-501/s/120007659144/scratchpad/features-large"; O="/Users/ueli/.l/3f08/xlsx-run"
bases=json.load(open(F+"/stage.json",encoding="utf-8"))["bases"]
files=[]; n=0
for rel in bases:
    src=f"{F}/tree/{rel}"
    if os.path.exists(src) and rel.endswith((".ts",".tsx",".json")):
        os.makedirs(os.path.dirname(f"{O}/{rel}"),exist_ok=True); shutil.copy(src,f"{O}/{rel}"); n+=1
    if rel.endswith((".ts",".tsx")) and os.path.exists(f"{O}/{rel}") and "🧪️tests" not in rel and ".test." not in rel: files.append(rel)
E="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
# live modules the rebased stage files need and the frozen base predates
for rel in [E+"/🧱️elements/🏛️ShellHost/🚧️agent-replacement-guard/🟦️.ts", "🧰️framework/🔨️modules/🐚️shell/🟦️.ts"]+([l for l in open("pins-live.txt",encoding="utf-8").read().split("\n") if l] if os.path.exists("pins-live.txt") else []):
    os.makedirs(os.path.dirname(f"{O}/{rel}"),exist_ok=True); shutil.copy(f"/Users/ueli/Documents/semio/{rel}",f"{O}/{rel}")
# the wgpu plugin handle of live imports a module that does not exist
wgpu=E+"/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts"
shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)),"xlsx-run-copy.plugin-handle.ts"),f"{O}/{wgpu}")
# the staged shell state projection is newer than the dock the frozen shell holds
shutil.copy(os.path.join(os.path.dirname(os.path.abspath(__file__)),"xlsx-run-copy.agent-shell-state.ts"),f"{O}/{E}/🧱️elements/🏛️ShellHost/🪞️agent-shell-state/🟦️.ts")
entry="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🟦️.tsx"
if os.path.exists(f"{O}/{entry}"): files.append(entry)
config=f"{O}/tsconfig.run.json"
json.dump({"extends":"./tsconfig.json","compilerOptions":{"noEmit":True,"incremental":False,"types":["node","bun","react","react-dom"]},"include":[],"files":files},open(config,"w",encoding="utf-8"),ensure_ascii=False)
import glob
tsc=glob.glob(f"{O}/node_modules/@typescript/typescript-*/lib/tsc*")[0]
try: out=subprocess.run([tsc,"-p",config,"--singleThreaded","--pretty","false"],cwd=O,capture_output=True,encoding="utf-8",env={**os.environ,"GOMEMLIMIT":"2500MiB"}).stdout
finally: os.remove(config)
bad=[l for l in out.splitlines() if re.search(r"error TS(2305|2307|2724|2614|2459|1192):",l) and "🧪️tests" not in l and ".test." not in l and "bun:" not in l]
print("copied",n,"checked",len(files),"import errors",len(bad))
for l in bad: print(re.sub(r"typeof import\(.*?\)","…",l)[:330])
