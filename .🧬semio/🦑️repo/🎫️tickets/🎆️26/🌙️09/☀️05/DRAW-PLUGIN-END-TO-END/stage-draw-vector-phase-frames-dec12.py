"""🧵 Give each vector phase its own stack frame without changing its work contract."""

import hashlib
import json
from pathlib import Path
import sys
import zipfile

ticket = Path(__file__).resolve().parent
scene, archive_name, expected = sys.argv[1:]
generated = ticket / '🗑️generated'
archive = generated / archive_name
assert hashlib.sha256(archive.read_bytes()).hexdigest() == expected

def detach_phase(body, label, name, with_document=False):
    """✂️ Relocate each existing phase body verbatim into its own method."""
    prefix = f'   "{label}"=>{{'
    original, = [line for line in body.splitlines() if line.startswith(prefix)]
    assert original.endswith('}')
    content = original[len(prefix):-1]
    source_param = 'document:&impl DrawingSceneSource,' if with_document else ''
    source_arg = 'document,' if with_document else ''
    call = f'   "{label}"=>self.{name}({source_arg}work,effect)?,'
    method = (
        f' #[inline(never)]\n fn {name}(&mut self,{source_param}work:&mut RetainedWorkLedger,'
        f'effect:&mut RetainedAllocationEffect<\'_>)->Result<(),DocumentSceneError>{{\n  {content}\n  Ok(())\n }}\n'
    )
    return body.replace(original, call), method

path = 'tree/' + scene + '/📋️prepare/🦀️.rs'
target = generated / f'draw-vector-phase-frames-{expected[:12]}.zip'
with zipfile.ZipFile(archive) as source:
    program = source.read(path).decode()
    start = program.index(' fn step(&mut self,document:', program.index("impl<'a> DocumentVectorJob<'a>"))
    end = program.index(' pub fn failure_pending', start)
    body = program[start:end]
    phases = [
        ('preparing', 'advance_preparation', True),
        ('tracing', 'advance_trace', False),
        ('text', 'advance_text', False),
        ('algorithms', 'advance_boolean', False),
    ]
    methods = []
    for label, name, with_document in phases:
        body, method = detach_phase(body, label, name, with_document)
        methods.append(method)
    program = program[:start] + body + ''.join(methods) + program[end:]

    manifest = json.loads(source.read('stage.json'))
    manifest['id'] = 'draw-vector-phase-frames-dec12'
    manifest['title'] = 'Bound Draw Vector Phase Stack Frames'
    with zipfile.ZipFile(target, 'x', zipfile.ZIP_DEFLATED) as stage:
        stage.writestr('stage.json', json.dumps(manifest, ensure_ascii=False))
        for entry in source.infolist():
            if entry.filename != 'stage.json':
                stage.writestr(entry, program.encode() if entry.filename == path else source.read(entry.filename))

with zipfile.ZipFile(target) as stage:
    assert stage.testzip() is None
print(target.name, hashlib.sha256(target.read_bytes()).hexdigest())
