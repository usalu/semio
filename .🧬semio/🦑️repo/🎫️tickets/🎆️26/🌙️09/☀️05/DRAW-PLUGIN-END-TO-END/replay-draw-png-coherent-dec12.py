"""🔗️ Replay the minimal cached compile graph for the exact staged PNG cursors."""
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import zipfile

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
out = generated / 'png-coherent'
out.mkdir(exist_ok=True)
base = (root / '.cache/b/r/m/u/l/p43afb/debug/build').resolve()
rust = root / '.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
joint_plan = 'joint-plan' in sys.argv[1:]
svg_test = joint_plan or 'svg-test' in sys.argv[1:]
codec_test = svg_test or 'codec-test' in sys.argv[1:]
target = (('semio_framework_pixels_codecs', '04a9c86dda116aaa') if codec_test
          else ('semio_framework_pixels', '05db0313b75aef91'))
test_support = {
    'semio_framework_value':('semio_framework_value','c2fd20ac28986b25'),
    'semio_framework_value_clone_source_testing':('semio_framework_value_clone_source_testing','de874a2c54c94169'),
    'semio_framework_value_testing_allocator':('semio_framework_value_testing_allocator','1b785073283427e0'),
    'png':('png','df3fcc79178fcccc'),
}
if svg_test:
    test_support.update({
        'semio_framework_job':('semio_framework_job','f407eafd877c74fe'),
        'semio_framework_2d_retire':('semio_framework_2d_retire','44dadccb27b39138'),
        'semio_framework_value_persistent':('semio_framework_value_persistent','659d60560da7bc75'),
    })
if joint_plan:
    joint = generated/'selector-wide'
    for response in ('probe.rsp', 'joint.rsp'):
        for line in (joint/response).read_text().splitlines():
            if '=' not in line:
                continue
            alias, file = line.split('=', 1)
            path = Path(file)
            if not path.is_relative_to(base) or path.suffix not in ('.rlib', '.rmeta', '.dylib'):
                continue
            name, identifier = path.stem.removeprefix('lib').rsplit('-', 1)
            test_support.setdefault(alias, (name, identifier))
units = {}
fingerprints = defaultdict(list)
units_by_fingerprint = defaultdict(list)

for path in base.glob('*/*/fingerprint/lib-*.json'):
    name = path.name.removeprefix('lib-').removesuffix('.json')
    key = (name, path.parents[1].name)
    fingerprint_file = path.with_suffix('')
    if not fingerprint_file.is_file():
        continue
    fingerprint = int.from_bytes(bytes.fromhex(fingerprint_file.read_text().strip()), 'little')
    units[key] = (path, json.loads(path.read_text()))
    fingerprints[name, fingerprint].append(key)
    units_by_fingerprint[fingerprint].append(key)

def direct(key):
    for _, alias, _, fingerprint in units[key][1]['deps']:
        if alias == 'build_script_build':
            continue
        candidates = fingerprints[alias, fingerprint]
        if not candidates and joint_plan:
            candidates = units_by_fingerprint[fingerprint]
        assert len(candidates) == 1, (key, alias, candidates)
        yield alias, candidates[0]

dirty = {}
def check_graph(key):
    if key not in dirty:
        dependents = [check_graph(child) for _, child in direct(key)]
        dirty[key] = key[0] == 'semio_framework_value_paged_list' or any(dependents)
    return dirty[key]

def unit_sources(key):
    path = units[key][0].parents[1] / 'out' / ('-'.join(key) + '.d')
    line = path.read_text().splitlines()[0]
    prefix = '/st-agent-56583e/'
    draw = Path('✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing')
    sources = []
    for source in shlex.split(line.split(': ', 1)[1]):
        if prefix in source:
            sources.append(Path(os.path.normpath(source.split(prefix, 1)[1])))
        elif joint_plan and source.startswith('🏅️standards/'):
            sources.append(Path(os.path.normpath(draw/source)))
    return sources

def unit_source(key):
    return unit_sources(key)[0]

check_graph(target)
if codec_test:
    for key in test_support.values():
        check_graph(key)
selected = [key for key, changed in dirty.items() if changed]
roots = {}
for key in selected:
    if joint_plan and not unit_sources(key):
        print('source origin unavailable', *key)
        continue
    source = unit_source(key)
    roots['-'.join(key)] = str(source)
    if not os.access(source, os.R_OK):
        print('source unavailable', key[0], source)
print('coherent dependencies', len(dirty), 'compiled units', len(selected))
for ext in ('rmeta', 'rlib'):
    estimated = sum(f.stat().st_size for key in selected for f in units[key][0].parents[1].glob('out/*.'+ext))
    print(ext, 'previous output size', estimated)
(out / ('joint-compile-plan.json' if joint_plan else 'compile-plan.json')).write_text(
    json.dumps(roots if joint_plan else {name: str(unit_source((name, ident))) for name, ident in selected},
               ensure_ascii=False))
if sys.argv[1:] in (['plan'], ['joint-plan']):
    raise SystemExit(0)

overrides = {}
stage = generated / os.environ.get('DRAW_PNG_COHERENT_STAGE','draw-png-source-and-output-coordinator-dec12.zip')
with zipfile.ZipFile(stage) as archive:
    for name in archive.namelist():
        if name.startswith('tree/'):
            overrides[Path(name[5:])] = archive.read(name)
with zipfile.ZipFile(generated/'png-production-closure-bases.zip') as archive:
    evidence = json.loads(archive.read('manifest.json'))
    peers = {path: row.get('sha256') for path, row in evidence['entries'].items()}
    for row in sorted(evidence['matches'],key=lambda row:row['hlc']):
        peers[row['path']] = row.get('sha256')
    for path, local in evidence['live'].items():
        peer=peers.get(path)
        if peer is None or peer == local or Path(path) in overrides:
            continue
        data = archive.read('peer/'+peer)
        assert hashlib.sha256(data).hexdigest()==peer
        overrides[Path(path)] = data

external = out/'authoritative'
if external.is_dir():
    for path in external.rglob('*'):
        if path.is_file():
            overrides[path.relative_to(external)] = path.read_bytes()

tree = out/'tree'
material = set(overrides).union(path for key in selected for path in unit_sources(key))
branches = {parent for path in material for parent in path.parents}
children = defaultdict(set)
for path in material:
    children[path.parent].add(path.name)
    for parent in path.parents:
        if parent != Path('.'):
            children[parent.parent].add(parent.name)
def materialize(path=Path('.')):
    dest = tree/path
    if (path in overrides or path in branches) and dest.is_symlink():
        dest.unlink()
    if path in overrides:
        dest.write_bytes(overrides[path])
    elif path in branches:
        dest.mkdir(exist_ok=True)
        existing = root/path
        names = set(child.name for child in existing.iterdir()) if existing.is_dir() and os.access(existing,os.X_OK) else set()
        for name in sorted(names | children[path]):
            materialize(path/name)
    elif not dest.exists() and not dest.is_symlink():
        dest.symlink_to(root/path)
materialize()

mode = 'codegen' if codec_test else sys.argv[1] if len(sys.argv)>1 else 'metadata'
assert mode in ('metadata','codegen')
build = out/mode
build.mkdir(exist_ok=True)
cached_dirs = [v for k in dirty for v in ('-L', 'dependency='+str(units[k][0].parents[1]/'out'))]
base_args = [str(rust), '-A', 'warnings', '-Zthreads=1', '-Cdebuginfo=0', '-Csymbol-mangling-version=v0']
seen = {}

def links(alias,key):
    if key in seen:
        stem = seen[key]
        candidates = [stem.with_suffix('.rmeta'), stem.with_suffix('.rlib')]
    else:
        stem = units[key][0].parents[1]/'out'/('lib'+'-'.join(key))
        candidates = [stem.with_suffix(ext) for ext in ('.rmeta','.dylib','.rlib')]
    paths = [candidate for candidate in candidates if candidate.is_file()]
    assert paths, (alias,key)
    return [v for candidate in paths for v in ('--extern', f'{alias}={candidate}')]

for key in selected:
    name, ident = key
    before = units[key][0].parents[1]/'out'/('lib'+'-'.join(key)+'.rmeta')
    listing = subprocess.run([str(rust), '-Zls=root', str(before)],check=True,text=True,capture_output=True).stdout
    edition = re.search(r'^edition (\d+)$', listing, re.M)[1]
    args = list(base_args) + ['--edition='+edition,'--crate-name',name,'--crate-type=rlib',
        '-Cmetadata=draw_png_coherent_'+ident,'-Cextra-filename=-'+ident,'--out-dir',str(build),
        '--emit='+('metadata,dep-info' if mode=='metadata' else 'metadata,dep-info,link'), '-L','dependency='+str(build)]
    args += cached_dirs
    for alias, child in direct(key):
        args += links(alias,child)
    for feature in json.loads(units[key][1]['features']):
        args += ['--cfg',f'feature="{feature}"']
    src = tree/unit_source(key)
    assert src.is_file(),src
    manifest_dir = (root/unit_source(key)).parent
    stem = build/('lib'+'-'.join(key))
    dep_info = build/('-'.join(key)+'.d')
    reusing = '--reuse-codegen' in sys.argv[1:] and dep_info.is_file() \
        and stem.with_suffix('.rmeta').is_file() and stem.with_suffix('.rlib').is_file()
    if '--rebuild-codecs' in sys.argv[1:] and key[0]=='semio_framework_pixels_codecs':
        reusing = False
        if stem.with_suffix('.rlib').is_file():
            stem.with_suffix('.rlib').unlink()
    if not reusing:
        print('compile', name, flush=True)
        result = subprocess.run(args + [str(src)],env={**os.environ,
        'TMPDIR':str(build),'CARGO_MANIFEST_DIR':str(manifest_dir),
            'CARGO_PKG_NAME':name.replace('_','-'),'CARGO_PKG_VERSION':'0.1.0',
        })
        if result.returncode:
            raise RuntimeError(f'{name} failed with {result.returncode}')
    seen[key] = stem
    if name == 'semio_framework_value_paged_list':
        assert '✍️original-octets/🦀️.rs' in dep_info.read_text()
    if name == 'semio_framework_pixels_codecs':
        assert str(tree/'🧰️framework/🔨️modules/🔲️pixels') in dep_info.read_text()
        assert '🎟️uri/📄️paged.rs' in dep_info.read_text()
print('coherent',mode,'completed',len(seen),'units')

if codec_test:
    arguments = ['-L','dependency='+str(build)] + cached_dirs
    for alias,key in {target[0]:target,**test_support}.items():
        arguments += links(alias,key)
    (out/'integration-deps.rsp').write_text('\n'.join(arguments)+'\n')
