from pathlib import Path
import os,platform,shutil,subprocess
root=Path(__file__).resolve().parent/"🗑️generated"
import sys
name=sys.argv[1]
env={**os.environ,"CARGO_HOME":str(Path(".cache/b/r/m/cargo/home").resolve()),"RUSTC":subprocess.check_output(["rustup","which","rustc"],text=True).strip(),"RUSTC_WRAPPER":"","CARGO_INCREMENTAL":"0","CARGO_PROFILE_TEST_DEBUG":"0","CARGO_PROFILE_DEV_DEBUG":"0","RUSTFLAGS":"-Zthreads=1","CARGO_TARGET_DIR":str(root/"pn"),"CARGO_BUILD_BUILD_DIR":str(root/"pb")}
destination=root/"pb/debug/build"
destination.mkdir(parents=True,exist_ok=True)
packages=subprocess.check_output(["cargo","tree","--offline","-p",name,"--prefix","none","--format","{p}"],text=True,env=env)
for package in sorted(set(line.split()[0] for line in packages.splitlines() if line.strip())):
    source=root/"b/debug/build"/package
    if not source.is_dir() or (destination/package).exists():continue
    if platform.system()=="Darwin":
        subprocess.run(["cp","-cRp",str(source),str(destination)],check=True)
    else:
        shutil.copytree(source,destination/package,symlinks=True)
for attempt in range(5):
    result=subprocess.run(["cargo","test","--config","profile.test.package.wasmparser.codegen-units=32","--offline","--jobs","1","-p",name,"--lib","--",*sys.argv[2:]],env=env)
    if result.returncode!=-15: break
sys.exit(result.returncode)
