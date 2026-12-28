"""Runs every readiness test that drives the loop, `failure-log` first, on one composition in one `repo stage test` call. Argument `live` tests only `failure-log` on the live tree, `lower` leaves `image-need-stage` out, `image-need` puts it in."""
import os,re,subprocess,sys
here=os.path.dirname(os.path.abspath(__file__));base=os.path.expanduser("~/.local/share/semio/");root="/Users/ueli/Documents/semio"
ready="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready"
first=ready+"/🧪️tests/🧷️failure-log/🟦️.ts";environment={**os.environ,"SEMIO_REPO_SELF_REINSTALL":"off"}
def run(*command): return subprocess.run(command,cwd=root,env=environment).returncode
mode=sys.argv[1]
if mode=="live": sys.exit(run("nice","-n","15","repo","test","file",first,"--language","en"))
chain=["5a8-1-stage","round-record-5a8-stage","b7-2-source-stage",*(["image-need-stage"] if mode=="image-need" else []),"ready-tests-repair-stage"]
name=f"ready-loop-{mode}-check-stage"
if run(sys.executable,"-I",here+"/ready-true-cause-compose.py",name,*chain): sys.exit(100)
files={}
for top in (root,*(base+stage+"/tree" for stage in chain)):
    for at,_,names in os.walk(os.path.join(top,ready)):
        for file in names:
            path=os.path.join(at,file)
            if file.endswith(".ts") and "🧪️tests" in path: files[os.path.relpath(path,top)]=open(path,encoding="utf-8").read()
chosen=sorted(path for path,text in files.items() if "bun:test" in text and re.search(r"runReadyV1|readyDecideV1",text) and re.search(r"\b(test|posix|describe)\(",text))
chosen.sort(key=lambda path:path!=first);print(len(chosen),"files",flush=True)
sys.exit(run("nice","-n","15","repo","stage","test",base+name,"--language","en","--",*chosen))
