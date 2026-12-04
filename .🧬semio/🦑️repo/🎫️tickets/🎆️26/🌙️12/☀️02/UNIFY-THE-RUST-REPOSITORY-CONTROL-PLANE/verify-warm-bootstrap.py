"""🧪 Run the Bash selection functions and real native publication below an isolated home."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(sys.argv[1]).resolve()
pair = Path(sys.argv[2]).resolve()
keep = Path(sys.argv[3]).resolve() if len(sys.argv) > 3 else None
ticket = Path(__file__).resolve().parent
modules = root/'🧰️framework/🛍️products/🦑️repo/🔨️modules'
bootstrap = modules/'🔩️native/🥾️bootstrap'
install = modules/'💻️client/🔌️mcp/📥️installation'
source = pair/'repo'
script = (bootstrap/'🐚️.sh').read_text()
section = script[script.index('link_user_tool() {'):script.index('#endregion 🔖️EnsureLauncher', script.index('ensure_launcher() {'))]
skip_start = script.index('if [ "$SKIP_REPO_BOOTSTRAP" != "1" ]; then')
skip_end = script.index('\nfi', skip_start) + len('\nfi')
skip_block = script[skip_start:skip_end]
settings = json.loads((bootstrap/'🧪️tests/🧫️fixtures/warm-repo.json').read_text())['cases']

def digest(file):
    with file.open('rb') as binary:
        return hashlib.file_digest(binary,'sha256').hexdigest()

def publication(home):
    home.mkdir(exist_ok=True)
    env = dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(home/'.local/share'), REPO_MCP_BIN=str(source),
               SEMIO_WORKSPACE_ROOT=str(root), SEMIO_RUNTIME_CACHE=str(root/'.cache/b/t/m'), SEMIO_LANGUAGE='en')
    subprocess.run([source, 'tools', 'exec', '--light', 'bun', '--', ticket/'verify-warm-installer.ts', root, 'repeat'],
                   env=env, check=True, timeout=40, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    return home/'.local/bin/repo'

stage_setup = '''import { appendFileSync, copyFileSync, mkdirSync, chmodSync } from "node:fs";
import { join } from "node:path";
const destination = process.argv[2];
appendFileSync(process.env.PROOF_LOG, "stage\\n");
mkdirSync(destination, {recursive:true});
const target = join(destination, "repo");
copyFileSync(process.env.PROOF_NATIVE, target);
chmodSync(target, 0o755);
'''
source_shell = 'set -euo pipefail\n' + section + '''
log() { :; }
'''
script_body = source_shell + skip_block + '''
printf '%s\\n' "${BOOTSTRAP_REPO:-}"
chosen="$(command -v repo || true)"
printf '%s\\n' "$chosen"
if [ -n "${BOOTSTRAP_REPO:-}" ]; then
  "$BOOTSTRAP_REPO" --version | sed -n '1p'
fi
'''

with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated', prefix='wb-') as name:
    scratch = Path(name)
    launcher = scratch/'stage.mjs'
    launcher.write_text(stage_setup)
    shadow = scratch/'shadow'
    shadow.mkdir()
    for tool in ('repo', 'go'):
        (shadow/tool).write_text('#!/bin/sh\nexit 99\n')
        (shadow/tool).chmod(0o755)
    warm = scratch/'w'
    stable = publication(warm)
    initial = (digest(stable), stable.stat().st_ino)
    stable_root = warm/'.local/share/semio/repo'
    pointer = stable_root/'current.json'
    before = pointer.read_bytes()
    publication(warm)
    assert (digest(stable), stable.stat().st_ino) == initial and pointer.read_bytes() == before
    for index,row in enumerate(settings):
        case = row['name']
        home = warm if case in ('warm','warm-repeated','skip') else scratch/str(index)
        home.mkdir(exist_ok=True)
        local = home/'.local/bin'
        public = local/'repo'
        log = scratch/f'obs-{index}'
        stage = home/'.local/share/semio/launcher/bin'
        if case == 'owned-stage-link':
            local.mkdir(parents=True)
            public.symlink_to(stage/'repo')
        if case == 'foreign-public':
            local.mkdir(parents=True)
            public.write_text('#!/bin/sh\nexit 0\n')
            public.chmod(0o755)
        if case == 'foreign-public-directory':
            local.mkdir(parents=True)
            public.mkdir()
        if case in ('damaged-public','damaged-backend','missing-active-pair','missing-public-and-active-pair','missing-dispatch-marker','missing-public-with-owned-pair'):
            publication(home)
            store = home/'.local/share/semio/repo'
            current = store/'g'/json.loads((store/'current.json').read_text())['generation']
            if case == 'damaged-public':
                with public.open('ab') as changed: changed.write(b'changed')
            elif case == 'damaged-backend':
                (current/'repo-build').write_bytes(b'unexpected backend')
            elif case in ('missing-active-pair','missing-public-and-active-pair'):
                (current/'repo').unlink()
                if case == 'missing-public-and-active-pair':
                    public.unlink()
                    local.rmdir()
            elif case == 'missing-dispatch-marker':
                (store/'dispatch-native.json').unlink()
            else:
                public.unlink()
        env = dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(home/'.local/share'), SEMIO_WORKSPACE_ROOT=str(root),
                   SEMIO_LANGUAGE='en', BOOTSTRAP_REPO='', LOCAL_BIN=str(local), LAUNCHER_BIN=str(stage), LAUNCHER_INSTALL=str(launcher),
                   INSTALLATION_VERIFY=str(install/'✅️verification/🟨️.mjs'), SKIP_REPO_BOOTSTRAP='1' if case=='skip' else '0',
                   PROOF_NATIVE=str(source), PROOF_LOG=str(log), PATH=str(shadow)+os.pathsep+os.environ['PATH'])
        result = subprocess.run(['/bin/bash','-c',script_body], env=env, encoding='utf8', capture_output=True, timeout=45)
        assert result.returncode == row['exit'], (row,result)
        calls = log.read_text().splitlines() if log.exists() else []
        assert calls == (['stage'] if row['stage'] else []), (row,calls)
        lines = result.stdout.splitlines()
        if row['identity'] == 'public':
            assert lines[:2] == [str(public),str(public)], (row,lines)
            assert lines[2].startswith('repo launcher'), lines
        if row['identity'] == 'stage':
            assert lines[0] == str(stage/'repo'), (row,lines)
        if case in ('warm','warm-repeated','skip'):
            assert (digest(stable), stable.stat().st_ino) == initial and pointer.read_bytes() == before
    if keep:
        assert not keep.exists()
        shutil.move(warm,keep)
print(f'{len(settings)} neutral bootstrap cases and repeated production publication passed')
