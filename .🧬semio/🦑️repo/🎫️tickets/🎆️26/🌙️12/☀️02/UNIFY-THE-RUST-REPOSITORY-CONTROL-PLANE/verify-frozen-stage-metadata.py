"""🧊 Verify frozen Stage selection and compare the Cargo lock modes."""
import json, os, subprocess, sys
from pathlib import Path

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
deps=generated/"entry/debug/deps"
marks=deps.parent/".fingerprint"
owner=next(Path("🧰️framework").glob("*/*repo/*/*library/*build/*land/*stage-run/*lock")).resolve()
unit=json.loads(next(marks.glob("*stage-lock-d2*/test-lib-*.json")).read_bytes())
compiler=subprocess.check_output(["rustup","which","rustc"],text=True).strip()
binary=generated/"stage-frozen-laws"
args=[compiler,"--edition=2021","--crate-name","semio_framework_repo_stage_lock","--test","-L","dependency="+str(deps),str(owner/"🦀️.rs"),"-o",str(binary)]
for _,name,_,fingerprint in unit["deps"]:
    token=fingerprint.to_bytes(8,"little").hex()
    for artifact in deps.glob(f"lib{name}-*.rlib"):
        key=artifact.stem.rsplit("-",1)[-1]
        marker=next(marks.glob(f"*-{key}/lib-{name}"),None)
        if marker and marker.read_text()==token:break
    else:raise ValueError(name)
    args+=["--extern",name+"="+str(artifact)]
env=dict(os.environ,CARGO_MANIFEST_DIR=str(owner/"📦️packages/🦀️rust"))
subprocess.run(args,check=True,env=env)
oracle=generated/"stage-frozen-oracle"
oracle.mkdir(exist_ok=True)
(oracle/"Cargo.toml").write_text('[package]\nname="stage-oracle"\nversion="0.1.0"\nedition="2021"\n[lib]\npath="lib.rs"\n[workspace]\n')
(oracle/"lib.rs").touch()
cargo=subprocess.check_output(["rustup","which","cargo"],text=True).strip()
env.update(RUSTC=compiler,RUSTC_WRAPPER="",RUSTC_WORKSPACE_WRAPPER="")
subprocess.run([cargo,"generate-lockfile","--offline"],cwd=oracle,env=env,check=True)
def metadata(flags):
    return subprocess.check_output([cargo,"metadata","--format-version=1","--no-deps",*flags],cwd=oracle,env=env)
assert metadata(["--frozen"])==metadata(["--offline","--locked"])
print("Cargo frozen and offline locked metadata are byte-identical",flush=True)
if len(sys.argv)>1:
    env.update(SEMIO_STAGE_TEST_ROOT=sys.argv[1],SEMIO_STAGE_TEST_CARGO=cargo)
flags=["--include-ignored"] if len(sys.argv)>1 else []
sys.exit(subprocess.call([binary,*flags,"--test-threads=1"],env=env))
