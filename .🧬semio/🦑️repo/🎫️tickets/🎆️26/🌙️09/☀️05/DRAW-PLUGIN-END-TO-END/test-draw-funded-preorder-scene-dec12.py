"""🔗️ Replay the combined selector and preparation proof using the exact funded preorder stage."""
from pathlib import Path
import subprocess
import sys
import zipfile

ticket, scene, stage = (Path(arg).resolve() for arg in sys.argv[1:4])
generated = ticket/'🗑️generated'
out = generated/'preorder-joint'
out.mkdir(exist_ok=True)
with zipfile.ZipFile(stage) as archive:
    prefix = 'tree/' + scene.relative_to(Path.cwd()).as_posix() + '/'
    for module in ('📋️prepare/🦀️.rs', '🔀️booleans/🦀️.rs'):
        name = prefix + module
        target = out/name
        if module.startswith('🔀️') and name not in archive.namelist():
            target.unlink(missing_ok=True)
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(archive.read(name))

build = (ticket/'build-trace-joint-scene-dec12.py').read_text()
old_output = '/Volumes/draw-trace-joint'
old_stage = str(generated/'trace-joint')
assert old_stage in build and old_output in build
build = build.replace(old_stage, str(out)).replace(old_output, str(out))
subprocess.run([sys.executable, '-c', build], check=True)
assert (out/'libsemio_s_artifact_draw_drawing_scene.rlib').stat().st_size > 0

run = (ticket/'trace-joint-proof-dec12.py').read_text()
old_archive = "generated / 'draw-hidden-trace-selector-integrated-dec12.zip'"
assert run.count(old_archive)==1 and run.count("generated / 'trace-joint'")==1
run = run.replace('Path(__file__).resolve().parent', f'Path({str(ticket)!r})')
run = run.replace(old_archive, f'Path({str(stage)!r})')
run = run.replace("generated / 'trace-joint'", f'Path({str(out)!r})')
run = run.replace(old_output, str(out))
subprocess.run([sys.executable, '-c', run], check=True)
