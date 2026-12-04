"""🔖 Check the authored build-script version alias against the Go and native frontends."""
from pathlib import Path
import tempfile, os, shutil, subprocess, sys
root=Path.cwd()
ticket=Path(__file__).resolve().parent
script=next(root.glob("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts"))
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated",prefix="sv-") as directory:
    work=Path(directory)
    executable=work/("repo.exe" if os.name=="nt" else "repo")
    shutil.copyfile(sys.argv[1],executable)
    executable.chmod(0o755)
    for lang in ("de","en"):
        for flag in ("-V","--version"):
            env=dict(os.environ,SEMIO_LANGUAGE=lang,SEMIO_WORKSPACE_ROOT=str(root),HOME=directory,XDG_DATA_HOME=directory,LOCALAPPDATA=directory)
            def run(binary,args):
                return subprocess.run([binary,*args],cwd=work,env=env,capture_output=True,timeout=10)
            expected=run(sys.argv[2],[script,"repo",flag])
            actual=run(executable,[script,"repo",flag])
            direct=run(executable,[flag])
            assert expected.returncode==actual.returncode==direct.returncode==0,(expected,actual)
            assert expected.stdout==actual.stdout==direct.stdout and actual.stderr==expected.stderr==direct.stderr==b""
    print("Both build-script version flags match direct version and the independent Go process in both languages")
