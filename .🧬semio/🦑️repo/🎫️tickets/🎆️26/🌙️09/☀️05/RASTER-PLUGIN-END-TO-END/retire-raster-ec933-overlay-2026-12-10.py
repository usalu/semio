from pathlib import Path
import json
import shutil
import subprocess

old = Path("/Users/ueli/.lv/o/3f08/o-aecc165eb27a")
active = Path("/Users/ueli/.lv/o/3f08/c/5073da4e905e")
digest = "ec93333442c13c2b6d008ca9156358b73291af260af7cf294728e78d0caed5ee"
run = Path(".cache/f/runs/20261210T174413356Z-28584-0ripyu/run.json")
publication = Path(".cache/b/p/m/c") / digest / "browser/prototype/modules/🖨️raster/.semio-artifact.json"
assert old.is_dir() and not old.is_symlink() and active.is_dir() and publication.is_file()
assert old.parent == active.parent.parent and {p.name for p in old.iterdir()} == {"w"}
receipt = json.loads((old / "w/.snapshot.json").read_bytes())
assert receipt["origin"] == str(Path.cwd()) and receipt["digest"] == digest
old_run = json.loads(run.read_bytes())
assert old_run["pid"] == 28584 and old_run["exitCode"] == 130
assert "dev playground raster wgpu prototype" in old_run["command"]
argv = subprocess.run(["ps", "-axo", "pid,command"], capture_output=True, text=True, check=True).stdout
assert not any(str(old) in line and " -c " not in line for line in argv.splitlines())
handles = subprocess.run(["/usr/sbin/lsof", "-n", "-P", "-F", "n"], capture_output=True, text=True, timeout=18)
assert handles.returncode in (0, 1) and not any(line.startswith("n" + str(old)) for line in handles.stdout.splitlines())
before = shutil.disk_usage(".").free
shutil.rmtree(old)
assert not old.exists() and active.is_dir() and publication.is_file()
print("Retired", old, "available bytes before", before, "after", shutil.disk_usage(".").free)
