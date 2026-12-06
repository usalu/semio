"""📋️ Exercise optimized pinned graph and project against their original physical comparators."""
from pathlib import Path as P
import hashlib,json,os,subprocess as S,sys
t=P(__file__).parent;g=t/"🗑️generated";r=g/"routes";cut=sys.argv[1];modes=sys.argv[2:]
root=P.cwd();source=root/".cache/s"/cut
row=json.loads((r/("fleet-release-"+cut+"-macos-qualification.log")).read_text().splitlines()[-1])["subject"]
binary=g/"accepted"/(row["binaryDigest"][:16]+"-"+row["receiptDigest"][:16])/"repo"
runtime=P.home()/"Library/Caches/semio/runtimes"
bun=next(runtime.glob("bun/*/bun"))
for mode in modes:
    assert mode in ("graph","project")
    comp=g/"cs"/("pinned-project-f15db4d98095" if mode=="graph" else "pinned-catalogue-95615ea71066")/"repo"
    env={**os.environ,"SEMIO_TOOL_BUN":str(bun),"SEMIO_RUNTIME_CACHE":str(runtime),"SEMIO_PROOF_NATIVE_REPO":str(binary),
         "SEMIO_PROOF_PINNED_"+mode.upper()+"_COMPARATOR":str(comp),"SEMIO_PROOF_RETAINED_REPO":str(g/"inputs-public-stage/repo-build"),
         "SEMIO_QUALIFICATION_SOURCE_CUT":os.environ.get("SEMIO_QUALIFICATION_SOURCE_CUT",str(root)),"SEMIO_PROOF_PINNED_GRAPH_CONTRACT_CUT":str(source),"SEMIO_PROOF_PROJECT_ONLY":"1",
         "SEMIO_PROOF_SHOW_CATALOGUE":"1","SEMIO_PROOF_PINNED_GRAPH_KERNEL":"1","SEMIO_PROOF_PINNED_GRAPH_GENERAL":"1",
         "SEMIO_NATIVE_STORAGE_BACKEND":"directory-partition","SEMIO_TEST_SANDBOX":"/Volumes/semio-input-proof","SEMIO_PRIVATE_REPOSITORY_PARENT":"/Volumes/semio-input-proof/n","SEMIO_TEST_ARTIFACT_DIR":str(g/"art")}
    if mode=="project":
        for key in ("SEMIO_PROOF_SHOW_CATALOGUE","SEMIO_PROOF_PINNED_GRAPH_GENERAL","SEMIO_PROOF_PINNED_GRAPH_COMPARATOR"):
            env.pop(key,None)
    if not source.exists():
        worker=r/(cut+"-worker.json")
        material=json.loads((r/("release-indexed-snapshot-"+os.environ["SEMIO_PROOF_ROSTER_KEY"]+".json")).read_bytes())
        expected,=[v for k,v in material.items() if "generations/" in k and "worker/" in k and k.endswith(".json")]
        assert hashlib.sha256(worker.read_bytes()).hexdigest()==expected
        env["SEMIO_PROOF_PINNED_GRAPH_CONTRACT_FILE"]=str(worker)
    test_name="public show project renders the exact admitted selected owner" if mode=="project" else "public show project and target catalogues use the admitted worker"
    label=os.environ.get("SEMIO_PINNED_LOG_SUFFIX","");assert all(c.isalnum() or c=="-" for c in label)
    with (r/(cut+"-optimized-pinned-"+mode+label+".log")).open("wb") as stream:
        S.run(["repo","--lang=en","capacity","run","--memory=768","--jobs=1","--","repo","--lang=en","tools","exec","--light","bun","--","test","--timeout","150000",t/"verify-public-input-fixture.ts","-t",test_name],stdout=stream,stderr=S.STDOUT,env=env,check=True)
