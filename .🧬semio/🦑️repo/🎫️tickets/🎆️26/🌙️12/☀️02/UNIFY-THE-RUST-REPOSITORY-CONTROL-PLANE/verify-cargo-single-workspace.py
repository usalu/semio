"""🧪 Verify real public single-member Cargo workspace test ownership."""
import hashlib,json,os,subprocess,sys,time
from pathlib import Path
root=Path.cwd()
ticket=Path(__file__).parent
fixture=ticket/"🗑️generated/cw-single/p/src/checks.rs"
binary=Path(sys.argv[1]).resolve(strict=True)
expect_native=sys.argv[2]=="native"
assert sys.argv[2] in ("native","retained")
assert fixture.read_text()=="#[test]\nfn single_owner_probe() { assert_eq!(2 + 2, 4); }\n"
environment={**os.environ,"SEMIO_REPO_PROFILE":"1"}
for language in ("en","de"):
 start=time.monotonic()
 result=subprocess.run([binary,"test-file","--dry-run","--json",f"--lang={language}",str(fixture.relative_to(root))],cwd=root,env=environment,capture_output=True,text=True,timeout=60)
 elapsed=round((time.monotonic()-start)*1000,1)
 assert result.returncode==0,(result.stdout,result.stderr)
 selection=json.loads(result.stdout)["files"][0]["selection"]
 assert (selection["crate"],selection["kind"],selection["target"])==("single_owner_probe","lib",None),selection
 assert selection["arguments"][-4:]==["test","-p","single_owner_probe","--lib"],selection
 assert ("\tcli.native.served\t" in result.stderr)==expect_native,result.stderr
 print(json.dumps({"language":language,"elapsedMs":elapsed,"native":expect_native,"selection":selection},ensure_ascii=False),flush=True)
print(json.dumps({"candidateSha256":hashlib.sha256(binary.read_bytes()).hexdigest()}))
