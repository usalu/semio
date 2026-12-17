from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
import sys
p=Path(__file__).parent
original=p/'check-canvas-source-succession-held-linked-dec13.py'
s=original.read_text()
needle='    build+=("semio-framework-job-native-turn","semio-framework-job-testing-caller")\n'
s=s.replace(needle,needle)
needle='    files={root/n.removeprefix("tree/"):z.read(n).decode() for n in z.namelist() if n.startswith("tree/")}\n'
extra='\ncontext=next(path for path in files if str(path).endswith("🧵️job/⏱️context/🦀️.rs"))\nfragment=(ticket/"canvas-issued-work-cursor-dec13.rs").read_text()\nfiles[context]+="\\nmod canvas_issued_work_cursor {\\n"+fragment+"\\n}\\n"\n'
assert s.count(needle)==1
s=s.replace(needle,needle+extra)
s=s.replace('        if package=="semio-framework-job-testing-caller":', '        if package=="semio-framework-job-context":\n            with entry.open("a") as fixture: fixture.write("\\nmod canvas_cursor_fixture {\\n"+fragment+"\\n}\\npub use canvas_cursor_fixture::fixture as fixture_issued_work_cursor;\\n")\n        if package=="semio-framework-job-testing-caller":')
s=s.replace('check-canvas-source-succession-held-dec13.rs','check-canvas-issued-work-cursor-dec13.rs')
sys.argv=[str(original),'wgpu-mounted-canvas-read-only-press-checked-candidate-dec13','--link-caller']
exec(compile(s,str(original),'exec'),{'__file__':str(original),'sha256':sha256})
