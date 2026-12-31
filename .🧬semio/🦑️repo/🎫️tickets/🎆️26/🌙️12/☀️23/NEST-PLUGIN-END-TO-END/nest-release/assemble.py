"""Assembles two independently verified runtime roots and a shared set of absolute assets for the Nest Pages site."""
import json, pathlib, re, shutil, sys
from files import from_build, shared_asset
HERE = pathlib.Path(__file__).parent
if len(sys.argv) != 5:
    sys.exit('Usage: assemble.py BUILD_2D BUILD_3D STAGE SITE_DEFINITION')
two, three, out, site_definition = (pathlib.Path(p).resolve() for p in sys.argv[1:])
if two == three or two.is_relative_to(three) or three.is_relative_to(two):
    sys.exit('Nest 2D and 3D require separate managed browser outputs')
if any(root == out or root.is_relative_to(out) or out.is_relative_to(root) for root in (two, three)):
    sys.exit('The Pages stage must be outside the managed browser outputs')
if out.exists() and any(p.name not in ('.git', 'README.md') for p in out.iterdir()):
    sys.exit(f'{out} holds more than .git and README.md')
conflicts = []
for source, name in ((two, '2d'), (three, '3d')):
    entry = source / 'index.html'
    if entry.is_symlink() or not entry.is_file():
        sys.exit(f'{source} has no owned index.html')
    for path in sorted(p for p in source.rglob('*') if p.is_file() and p.name != '.DS_Store'):
        relative = path.relative_to(source).as_posix()
        if not from_build(relative):
            continue
        if path.is_symlink() or not path.resolve().is_relative_to(source):
            sys.exit(f'{source}/{relative}: browser asset is not an owned file')
        target = out / name / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, target)
        if shared_asset(relative):
            shared = out / relative
            if shared.exists():
                if shared.read_bytes() != path.read_bytes():
                    conflicts.append(f'{relative}: shared absolute asset differs between the two releases')
            else:
                shared.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, shared)
    page = entry.read_text(encoding='utf-8')
    if 'injectIntoGlobalHook' in page or '/@vite/client' in page:
        sys.exit(f'{source}/index.html: development entry in a release build')
    page, titles = re.subn(r'<title>.*?</title>', f'<title>semio · Nest {name.upper()}</title>', page)
    page, bases = re.subn(r'(<meta charset="UTF-8" />)', lambda match: match.group(0) + f'\n    <base href="/{name}/" />', page)
    if titles != 1 or bases != 1:
        sys.exit(f'{source}/index.html: unexpected page')
    (out / name).mkdir(parents=True, exist_ok=True)
    (out / name / '🧾️packed.json').write_text(
        json.dumps({'schema': 'semio.web.packed-files/v1', 'files': []}) + '\n',
        encoding='utf-8',
    )
    (out / name / 'index.html').write_text(page, encoding='utf-8')
site = json.loads(site_definition.read_text(encoding='utf-8'))
previews = out / 'nest-previews'
previews.mkdir()
for filename in {site['icon'], *(editor['picture'] for editor in site['editors'])}:
    if pathlib.Path(filename).name != filename:
        sys.exit('Expected an owned site picture filename')
    shutil.copyfile(site_definition.parent / filename, previews / filename)
start = (HERE / 'index.html').read_text(encoding='utf-8')
(out / 'index.html').write_text(start, encoding='utf-8')
(out / '404.html').write_text(start, encoding='utf-8')
(out / '.nojekyll').write_text('')
(out / 'CNAME').write_text('nest.semio-tech.com\n')
(out / '🧾️packed.json').write_text(
    json.dumps({'schema': 'semio.web.packed-files/v1', 'files': []}) + '\n',
    encoding='utf-8',
)
FORBIDDEN = {
    'local address': rb'(?<![\w.-])(?:localhost|127\.0\.0\.1|192\.168\.\d+\.\d+|10\.\d+\.\d+\.\d+|100\.(?:6[4-9]|[7-9]\d|1[01]\d|12[0-7])\.\d+\.\d+):\d+',
    'local path': rb'/(?:Users|home)/[\w.-]+/',
    'private network name': rb'[\w-]+\.ts\.net\b',
    'token': rb'(?<![\w-])(?:sk-(?:ant-|proj-)?[A-Za-z0-9_]{32,}|gh[pousr]_[A-Za-z0-9]{36,}|tskey-[a-z]+-[A-Za-z0-9]{10,})',
}
HASHED = re.compile(r'-[A-Za-z0-9_-]{8}\.[a-z0-9]+$')
findings, short_cache = conflicts, []
for path in sorted(p for p in out.rglob('*') if p.is_file() and '.git' not in p.relative_to(out).parts):
    relative = path.relative_to(out).as_posix()
    if path.stat().st_size > 100_000_000:
        findings.append(f'{relative}: over 100 MB')
    if path.suffix == '.map':
        findings.append(f'{relative}: source map')
    segments = pathlib.PurePosixPath(relative).parts
    asset_root = segments[1] if segments[0] in ('2d', '3d') else segments[0]
    if asset_root in ('assets', '🧶️bundles') and not HASHED.search(path.name):
        findings.append(f'{relative}: bundle name is not content-hashed')
    elif not HASHED.search(path.name):
        short_cache.append(relative)
    data = path.read_bytes()
    findings += [f'{relative}: {label}' for label, pattern in FORBIDDEN.items() if re.search(pattern, data)]
print(f'unhashed, serve without long caching ({len(short_cache)}):', *short_cache, sep='\n  ')
print('\n'.join(findings) or 'clean')
sys.exit(1 if findings else 0)
