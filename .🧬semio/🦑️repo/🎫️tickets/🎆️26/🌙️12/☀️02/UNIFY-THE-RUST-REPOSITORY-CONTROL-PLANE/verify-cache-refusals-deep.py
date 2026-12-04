"""🧪 Verify deterministic native refusals and cancellable deep loose-cache walks via the public CLI."""

import hashlib
import json
import os
from pathlib import Path
import selectors
import signal
import subprocess
import sys
import tempfile
from time import monotonic

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / '🗑️generated'
ROOT = next(parent for parent in TICKET.parents if (parent / 'Cargo.toml').is_file())
MODULES = ROOT / '🧰️framework/🛍️products/🦑️repo/🔨️modules'
CURRENT = Path(sys.argv[1]).resolve()
BASELINE = GENERATED / 'control-case-release/2e5f956be5389044dc49df1003aad2e47be30d56bdd36186102d428658f49df9/repo'
LEDGER_FILE = '.🧬semio/🦑️repo/⚡️cache/🧭️size-ledger.json'
FIXTURE = MODULES / '📚️library/🏗️build/🧹️cache-gc/📋️status/🧪️tests/🧫️fixtures/deep-loose.json'
ENV = dict(os.environ, SEMIO_REPO_PROFILE='1')


def call(binary, arguments, cwd=ROOT, env=ENV):
    return subprocess.run([binary, *arguments], cwd=cwd, env=env, capture_output=True, timeout=100, text=True)


def refusal_cases():
    cases = [('--area=DOES-NOT-EXIST',), ('--budget=garbage',), ('--json','--json'), ('--area',), ('--area=rust,',), ('--made-up',)]
    for language in ('en','de'):
        prefix = 'Internal error: ' if language=='en' else 'Interner Fehler: '
        suffix = ' (reference ' if language=='en' else ' (Referenz '
        footer = 'repository:command failed with exit code 1' if language=='en' else 'repository:command ist mit Exitcode 1 fehlgeschlagen'
        for options in cases:
            args = [f'--lang={language}','cache','status',*options]
            old = call(BASELINE,args)
            native = call(CURRENT,args)
            assert native.returncode==old.returncode==1 and not native.stdout and not old.stdout,(args,native.returncode,old.returncode)
            assert 'cache_status::try_run' in native.stderr,args
            def stable(stderr):
                lines=stderr.splitlines(); boundary=next(index for index,line in enumerate(lines) if line.startswith(prefix)); terminal=lines[boundary:boundary+2]
                message='\n'.join(terminal).removeprefix(prefix); body,reference=message.rsplit(suffix,1)
                assert reference==hashlib.sha256(('Error\n'+body).encode()).hexdigest()[:8]+')',terminal
                assert lines[boundary+2:].count(footer)==1,lines[boundary:]
                return [*terminal,footer]
            assert stable(native.stderr)==stable(old.stderr),(args,stable(native.stderr),stable(old.stderr))
        print(json.dumps({'refusalLanguage':language,'cases':len(cases)}),flush=True)


def deep_cases():
    case=json.loads(FIXTURE.read_text()); area_id=case['area']
    with tempfile.TemporaryDirectory(prefix='cache-pub-',dir=GENERATED) as folder:
        root=Path(folder).resolve()
        (root/'package.json').write_text('{"name":"cache-proof","workspaces":[]}')
        (root/'📋️project.json').write_text('{"name":"cache-proof"}')
        (root/'🧰️framework').symlink_to(ROOT/'🧰️framework', target_is_directory=True)
        area=root/'.cache'/area_id; area.mkdir(parents=True)
        for name,body in case['files']:
            file=area/name; file.parent.mkdir(parents=True,exist_ok=True); file.write_text(body)
        os.link(area/case['hardlink'][0],area/case['hardlink'][1]); outside=root/'outside';outside.write_text('file outside charged area');(area/case['symlink']).symlink_to(outside)
        args=['--repo',str(root),'--lang=de','cache','status','--deep',f'--area={area_id}','--json','--budget=48GiB']
        result=call(CURRENT,args)
        assert result.returncode==0 and 'cache_status::try_run' in result.stderr,result.stderr[-2200:]
        [row]=json.loads(result.stdout)['areas']; expected=sum(info.st_blocks*512 or info.st_size for name in case['filesToCharge'] if (info:=(area/name).stat()))
        assert row['entries']==case['entries'] and row['usedBytes']==expected and row['source']=='walked',row
        ledger=root/LEDGER_FILE; predecessor=ledger.read_bytes(); assert json.loads(predecessor)['records'][area_id]['usedBytes']==expected
        many=area/'cancel-entries';many.mkdir()
        for index in range(16000): (many/str(index)).touch()
        running=subprocess.Popen([CURRENT,*args], cwd=ROOT, env=ENV, stdout=subprocess.PIPE, stderr=subprocess.PIPE, bufsize=0)
        try:
            with selectors.DefaultSelector() as ready:
                ready.register(running.stderr,selectors.EVENT_READ)
                deadline=monotonic()+30
                marker=f'[script] cache:status:{area_id} (0)'.encode()
                started=bytearray()
                while marker not in started:
                    assert ready.select(max(0,deadline-monotonic())),'timed out waiting for native scan progress'
                    chunk=os.read(running.stderr.fileno(),8192)
                    assert chunk and len(started)<65536,started.decode()
                    started.extend(chunk)
            running.send_signal(signal.SIGTERM)
            stdout,stderr=running.communicate(timeout=20)
        finally:
            if running.poll() is None: running.kill();running.communicate(timeout=5)
        diagnostics=(started+stderr).decode()
        assert running.returncode==130 and 'cache_status::try_run' in diagnostics,(running.returncode,diagnostics[-1500:])
        assert ledger.read_bytes()==predecessor,'a cancelled probe changed the measured ledger'
        assert stdout.decode().strip()=='Cache-Sammlung abgebrochen',stdout
        print(json.dumps({'deepArea':area_id,'entries':row['entries'],'usedBytes':expected,'cancellationExit':running.returncode,'preservedLedger':True}),flush=True)


refusal_cases()
if os.name == 'posix': deep_cases()
