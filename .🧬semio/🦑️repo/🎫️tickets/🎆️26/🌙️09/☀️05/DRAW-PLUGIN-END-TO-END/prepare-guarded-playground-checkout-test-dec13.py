"""🧩 Prepare exact staged playground, land and checkout test inputs."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import contextlib, difflib, io, json, runpy, subprocess, sys

ticket=Path(__file__).parent
out=ticket/'🗑️generated'
def render(path,args):
    result=io.StringIO(); previous=sys.argv
    try:
        sys.argv=[str(path),*args]
        with contextlib.redirect_stdout(result): runpy.run_path(str(path),run_name='__main__')
    finally: sys.argv=previous
    return result.getvalue()
original=subprocess.check_output
def nested(argv,**options):
    assert argv[0]==sys.executable and options=={'text':True}
    return render(Path(argv[1]),argv[2:])
try:
    subprocess.check_output=nested
    playground=render(ticket/'stage-playground-pinned-generation-dec12.py',['playground'])
    guarded_owner=render(ticket/'guarded-driver-patch.py',['--owner'])
    guarded_driver=render(ticket/'guarded-driver-patch.py',['--driver'])
finally: subprocess.check_output=original
with ZipFile(out/'playground-pinned-generation-dec12.zip') as draft:
    name=next(p for p in draft.namelist() if p.endswith('🎛️commands/🛠️dev/📸️cut/🟦️.ts'))
    assert draft.read(name).decode()==playground
with ZipFile(out/'playground-pinned-generation-dec12-route0921-dependencies-peer.zip') as capture:
    report=json.loads(capture.read('manifest.json'))
    path='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts'
    entry=report['effective'][path]; parser=capture.read('peer/'+entry['sha256'])
    assert sha256(parser).hexdigest()==entry['sha256']
(out/'gp.ts').write_text(playground)
(out/'gparser.ts').write_bytes(parser)
def rebase(local, candidate, capture):
    report=json.loads(capture.read('manifest.json'))
    entry=report['effective'][str(local)]
    peer=capture.read('peer/'+entry['sha256']).decode()
    assert sha256(peer.encode()).hexdigest()==entry['sha256']
    old,new=local.read_text().splitlines(keepends=True),peer.splitlines(keepends=True)
    for tag,a,b,c,d in reversed(difflib.SequenceMatcher(a=old,b=new,autojunk=False).get_opcodes()):
        if tag=='equal':continue
        before,after=''.join(old[a:b]),''.join(new[c:d])
        if not before:
            assert a<len(old)
            before=old[a];after+=before
        assert candidate.count(before)==1,(str(local),a,b,c,d)
        candidate=candidate.replace(before,after,1)
    return candidate
root=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev')
schema=render(ticket/'guarded-request-patch.py',['--schema'])
with ZipFile(out/'guarded-playground-checkout-dec13-route0924-dependencies-peer.zip') as capture:
    guarded_driver=rebase(root/'🎮️playground/📸️prepared/🟦️.ts',guarded_driver,capture)
    schema=rebase(root/'🌱️birth/🧬️schema/🔣️.json',schema,capture)
(out/'gd-owner.ts').write_text(guarded_owner)
(out/'gd-driver.ts').write_text(guarded_driver)
(out/'gd-parser.ts').write_text(render(ticket/'guarded-request-patch.py',['--parser']))
(out/'gd-schema.json').write_text(schema)
(out/'gd-birth.ts').write_text(render(ticket/'guarded-dispatch-patch.py',['--birth']))
(out/'gd-dev.ts').write_text(render(ticket/'guarded-dispatch-patch.py',['--dev']))
serve=(root/'🎮️playground/🟦️.ts').read_text()
needle='  if (!request) throw refuseDevV1("failed","playground.usage-dev-playground-variant-react-wgpu-native");'
assert serve.count(needle)==1
serve=serve.replace(needle,needle+'\n  if (request.guardedStage) throw Error("Guarded playground execution is not yet available");',1)
(out/'gd-serve.ts').write_text(serve)
with ZipFile(out/'guarded-playground-route-dec13-root0935-dependencies-peer.zip') as capture:
    report=json.loads(capture.read('manifest.json'))
    path=str(root/'🌱️birth/📸️cut-flag/🟦️.ts')
    entry=report['effective'][path]; peer=capture.read('peer/'+entry['sha256'])
    assert sha256(peer).hexdigest()==entry['sha256']
    (out/'gflag.ts').write_bytes(peer)
render(ticket/'prepare-guarded-land-checkout-test-dec13.py',[])
