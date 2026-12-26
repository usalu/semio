"""🔎️ Runs every set 2 and second-build step on a throwaway clone of live-next, inside a sandbox that denies writes anywhere
else, and reports what each step would still change: audit.py <step …>. Copy-from-live steps take gateway-src as their source."""
import os, pathlib, shutil, subprocess, sys, time

ROOT = pathlib.Path("/Users/ueli/Documents/semio")
C = ROOT / ".cache/native-mcp"
LIVE_NEXT, CLONE, SOURCE = C / "live-next", C / "set2-audit", C / "gateway-src"
T = pathlib.Path(__file__).resolve().parents[1]
INSIDE = CLONE / T.relative_to(ROOT)

def prepare():
    assert CLONE.is_dir(), "refresh the existing audit tree, never a new full clone"
    subprocess.run(["rsync", "-a", "--delete", "--exclude", "target", str(LIVE_NEXT) + "/", str(CLONE) + "/"], check=True)
    shutil.rmtree(INSIDE, ignore_errors=True)
    INSIDE.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsync", "-a", "--exclude", "🗑️generated", "--exclude", "node_modules", str(T) + "/", str(INSIDE) + "/"], check=True)
    (CLONE / ".cache/native-mcp").mkdir(parents=True, exist_ok=True)
    for name in ("src",):
        link = CLONE / ".cache/native-mcp" / name
        if not link.exists():
            link.symlink_to(CLONE)

PROFILE = f'(version 1)(allow default)(deny file-write*)(allow file-write* (subpath "{CLONE}") (subpath "/dev") (subpath "/private/tmp") (subpath "/private/var/folders"))'

def rewritten(script, from_source):
    path = INSIDE / script
    text = path.read_text()
    if from_source:
        for old in ('LIVE = pathlib.Path("/Users/ueli/Documents/semio")', 'root = pathlib.Path("/Users/ueli/Documents/semio")'):
            text = text.replace(old, old.replace("/Users/ueli/Documents/semio", str(SOURCE)))
        text = text.replace("'.cache/native-mcp/src/'", repr(str(CLONE) + "/")).replace('LIVE / ".cache/native-mcp/src"', f'pathlib.Path("{CLONE}")').replace('root / ".cache/native-mcp/src"', f'pathlib.Path("{CLONE}")')
        text = text.replace("os.chdir('/Users/ueli/Documents/semio')", f"os.chdir('{SOURCE}')")
    else:
        text = text.replace("/Users/ueli/Documents/semio", str(CLONE))
    out = path.with_name("audit-" + path.name)
    out.write_text(text)
    return out

def snapshot():
    marker = CLONE / ".audit-marker"
    marker.write_text("")
    time.sleep(0.05)
    return marker

def changed(marker):
    run = subprocess.run(["find", str(CLONE), "-newer", str(marker), "-type", "f", "-not", "-path", "*/.🧬semio/*", "-not", "-path", "*__pycache__*"], capture_output=True, text=True)
    return [pathlib.Path(p) for p in run.stdout.splitlines()]

def restore(files):
    for path in files:
        origin = LIVE_NEXT / path.relative_to(CLONE)
        if origin.exists():
            shutil.copy2(origin, path)
        else:
            path.unlink()

STEPS = dict(line.split("|", 1) for line in (T / "set2-audit/steps.txt").read_text().splitlines() if line)
prepare()
for name in sys.argv[1:] or STEPS:
    spec = STEPS[name].split("|")
    script, mode, args = spec[0], spec[1], spec[2].split()
    if not (INSIDE / script).exists():
        print(f"{name}|no script file", flush=True)
        continue
    run_path = rewritten(script, mode == "source")
    args = [a.replace("@", str(CLONE)) for a in args]
    marker = snapshot()
    cwd = SOURCE if mode == "source" else CLONE
    try:
        done = subprocess.run(["sandbox-exec", "-p", PROFILE, "python3", str(run_path), *args], capture_output=True, text=True, cwd=cwd, timeout=600)
        code, out = done.returncode, (done.stdout + done.stderr).strip()
    except subprocess.TimeoutExpired:
        code, out = -1, "timeout"
    files = changed(marker)
    tail = out.splitlines()[-1][:200] if out else ""
    record = T / "🗑️generated/set2-audit"
    record.mkdir(parents=True, exist_ok=True)
    text = out + "\n"
    for path in files:
        origin = LIVE_NEXT / path.relative_to(CLONE)
        text += subprocess.run(["diff", "-u", str(origin if origin.exists() else "/dev/null"), str(path)], capture_output=True, text=True).stdout
    (record / (name.replace(" ", "-") + ".diff")).write_text(text)
    print(f"{name}|rc={code}|changes={len(files)}|{','.join(str(f.relative_to(CLONE)).split('🔨️modules/')[-1][:70] for f in files[:4])}|{tail}", flush=True)
    restore(files)
