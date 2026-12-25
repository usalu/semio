"""Assembles and checks the static nest site: assemble.py <built-2d-dir> <built-3d-dir> <out-dir> (each build made with base /; identical files are shared at the root)."""
import pathlib, re, shutil, sys
HERE = pathlib.Path(__file__).parent
two, three, out = (pathlib.Path(p).resolve() for p in sys.argv[1:4])
if out.exists() and any(p.name not in ('.git', 'README.md') for p in out.iterdir()):
    sys.exit(f'{out} holds more than .git and README.md')
UNUSED = ('🖼️assets/🖼️images', '🖼️assets/🌱️metabolism', '🖼️assets/🗺️tile-proxy', '🖼️assets/🏚️abbau-aufbau', '🖼️assets/🏗️builder', '🖼️assets/📦️packages', '🖼️assets/🔍️resolver',
          '🖼️assets/🌐️published-page', '🔌️plugin-modules/🪺️nest/🧾️sources.json', '🔌️plugin-modules/🪺️nest/interfaces')
PAGES = ('index.html', '404.html', '🌐️.html')
conflicts = []
for source, name in ((two, '2d'), (three, '3d'))[: 1 if str(sys.argv[2]) == '-' else 2]:
    if not (source / 'index.html').is_file():
        sys.exit(f'{source} has no index.html')
    for path in sorted(p for p in source.rglob('*') if p.is_file() and p.name != '.DS_Store'):
        relative = path.relative_to(source).as_posix()
        if relative in PAGES or relative.endswith('.d.ts') or any(relative == u or relative.startswith(u + '/') for u in UNUSED):
            continue
        target = out / relative
        if target.exists():
            if target.read_bytes() != path.read_bytes():
                conflicts.append(f'{relative}: the two builds differ')
            continue
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, target)
    page = (source / 'index.html').read_text(encoding='utf-8')
    page = re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', '', page, flags=re.S)
    page, titles = re.subn(r'<title>.*?</title>', f'<title>semio · Nest {name.upper()}</title>', page)
    page, bases = re.subn(r'(<meta charset="UTF-8" />)', r'\1\n    <base href="/" />', page)
    if titles != 1 or bases != 1 or 'injectIntoGlobalHook' in page:
        sys.exit(f'{source}/index.html: unexpected page')
    (out / name).mkdir(parents=True, exist_ok=True)
    (out / name / 'index.html').write_text(page, encoding='utf-8')
start = (HERE / 'index.html').read_text(encoding='utf-8')
if sys.argv[2] == '-':
    start, count = re.subn(r'<li><a href="/3d/">.*?</a></li>', '<li><div aria-disabled="true"><strong>3D</strong><span lang="en">In progress</span><span lang="de">In Arbeit</span></div></li>', start, flags=re.S)
    assert count == 1
(out / 'index.html').write_text(start, encoding='utf-8')
(out / '404.html').write_text(start, encoding='utf-8')
(out / '.nojekyll').write_text('')
(out / 'CNAME').write_text('nest.semio-tech.com\n')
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
    if relative.split('/')[0] in ('assets', '🧶️bundles') and not HASHED.search(path.name):
        findings.append(f'{relative}: bundle name is not content-hashed')
    elif not HASHED.search(path.name):
        short_cache.append(relative)
    data = path.read_bytes()
    rewritten = re.sub(rb'127\.0\.0\.1:(?:7777|8787)', b'hub.invalid', data) if path.suffix in ('.js', '.json') else data
    if rewritten != data:
        path.write_bytes(rewritten)
        data = rewritten
    findings += [f'{relative}: {label}: {match.group()[:80]!r}' for label, pattern in FORBIDDEN.items() if (match := re.search(pattern, data))]
print(f'unhashed, serve without long caching ({len(short_cache)}):', *short_cache, sep='\n  ')
print('\n'.join(findings) or 'clean')
sys.exit(1 if findings else 0)
