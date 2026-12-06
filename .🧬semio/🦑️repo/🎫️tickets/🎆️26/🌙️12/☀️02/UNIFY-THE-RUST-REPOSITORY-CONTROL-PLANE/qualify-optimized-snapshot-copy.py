"""🪞️ Exercise the frozen normal capture and raw protocol against the registered optimized subject."""
from pathlib import Path as P
import hashlib,os,re,subprocess as S,sys,time,json
from release_subject import identify
t=P(__file__).parent;g=t/"🗑️generated";r=g/"routes";cut=sys.argv[1]
stage=P.cwd()/".cache/s"/cut;receipt=json.loads((stage/".snapshot.json").read_bytes());log=r/("fleet-release-"+cut+"-macos-qualification.log")
deadline=time.monotonic()+3600
while time.monotonic()<deadline:
    if log.exists():
        with log.open() as f:first=f.readline()
        if first.endswith("\n"):break
    time.sleep(2)
else:raise TimeoutError("Optimized binary publication")
binary=P(first.strip());subject=identify(binary);assert subject["sourceDigest"]==receipt["digest"]
materials=json.loads((r/"native-snapshot-batch-materials.json").read_text())
if len(sys.argv)>2:
    selected=json.loads((r/("release-indexed-snapshot-"+sys.argv[2]+".json")).read_bytes())
    materials={name:selected[name] for name in materials}
for path,digest in materials.items():assert hashlib.sha256((stage/path).read_bytes()).hexdigest()==digest,path
snapshot=stage/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot"
env={**os.environ,"SEMIO_TEST_ARTIFACT_DIR":str(g),"SEMIO_NATIVE_COPY_TEST_REPO":str(binary)}
suites=[snapshot/"🪟️copy/🧪️tests/batch-files.test.ts",snapshot/"⏩️advance/🧪️tests/batch-acquire.test.ts"]
driver=r/(cut+"-optimized-snapshot-copy.test.ts")
corrected=P.cwd()/suites[1].relative_to(stage)
adapted=r/(cut+"-snapshot-acquire-harness.ts")
def sealed_import(match):
    return "from "+json.dumps(str((suites[1].parent/match[1]).resolve()),ensure_ascii=False)
if len(sys.argv)==2:
    adapted.write_text(re.sub(r'from "(\.[^"]+)"',sealed_import,corrected.read_text()))
    suites[1]=adapted
driver.write_text("".join("import "+json.dumps(str(path),ensure_ascii=False)+";\n" for path in suites))
log=r/(cut+"-optimized-snapshot-copy.log")
with log.open("wb") as stream:
    S.run(["repo","--lang=en","tools","exec","--light","bun","--","test","--cwd",str(r),"./"+driver.name],env=env,stdout=stream,stderr=S.STDOUT,check=True)
receipt=log.read_text();assert "6 pass" in receipt and "0 fail" in receipt and " skip" not in receipt
print(json.dumps(subject),flush=True)
