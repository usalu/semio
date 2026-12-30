from pathlib import Path
from edit import edit
T = Path(__file__).resolve().parent.parent

edit(T / "make-site.py",
('''SITE_LIMIT = 1024 * 1024 * 1024
''', '''SITE_LIMIT = 1024 * 1024 * 1024
RETAINED = "retained:"
HASHED_BUNDLE = re.compile(r"🧶️bundles/(?:[^/]+/)*[^/]+-[A-Za-z0-9_-]{8}\\.[a-z0-9]+")
'''),
('''def read_manifest(target):
    """📜️ Read the previous handoff and fingerprint the exact bytes used for planning."""''', '''def read_manifest(target):
    """📜️ Read the released files, the bundles retained from the release before, and the fingerprint of the manifest."""'''),
('''        return {}, None
''', '''        return {}, {}, None
'''),
('''    if not isinstance(previous, dict) or any(
        not isinstance(value, str) or not re.fullmatch(r"[a-f0-9]{64}", value)
        for value in previous.values()
    ):
        raise ValueError("invalid deployment manifest")
    return previous, hashlib.sha256(encoded).hexdigest()
''', '''    if not isinstance(previous, dict) or any(
        not isinstance(value, str) or not re.fullmatch(f"(?:{RETAINED})?[a-f0-9]{{64}}", value)
        or value.startswith(RETAINED) and not HASHED_BUNDLE.fullmatch(name)
        for name, value in previous.items()
    ):
        raise ValueError("invalid deployment manifest")
    released = {name: value for name, value in previous.items() if not value.startswith(RETAINED)}
    kept = {name: value.removeprefix(RETAINED) for name, value in previous.items() if value.startswith(RETAINED)}
    return released, kept, hashlib.sha256(encoded).hexdigest()


def retained_bundles(released, kept, wanted):
    """🛟️ Keep the hashed bundles of exactly one earlier release, so that an entry page cached before the deployment still loads;
    publishing the same release again keeps the same ones. @see https://docs.github.com/en/pages/getting-started-with-github-pages"""
    republished = {**released, "CNAME": None} == {**wanted, "CNAME": None}
    return {name: digest for name, digest in (kept if republished else released).items()
            if name not in wanted and HASHED_BUNDLE.fullmatch(name)}
'''),
('''    previous, old_manifest = read_manifest(target)
    destinations''', '''    released, kept, old_manifest = read_manifest(target)
    previous = {**kept, **released}
    retained = retained_bundles(released, kept, wanted)
    destinations'''),
('''        originals[name] = current
        if name == "CNAME"''', '''        originals[name] = current
        if name in retained:
            if current is None:
                del retained[name]
            elif current != retained[name]:
                raise ValueError(f"checkout contains a local file or edit: {name}")
            else:
                sizes[name] = path.stat().st_size
            continue
        if name == "CNAME"'''),
('''    return artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest
''', '''    return artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest, retained
'''),
('''def install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest):''', '''def install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest, retained):'''),
('''        receipt.write_text(json.dumps(wanted, ''', '''        recorded = {**wanted, **{name: RETAINED + digest for name, digest in retained.items()}}
        receipt.write_text(json.dumps(recorded, '''),
('''        artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest = plan(''', '''        artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest, retained = plan('''),
('''            install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest)
''', '''            install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest, retained)
'''),
('''        "removed": len(obsolete),
''', '''        "removed": len(obsolete),
        "retained": len(retained),
'''))

edit(T / "verify-installed-pages.mjs",
('''const sha = data =>''', '''const RETAINED = "retained:";
const HASHED_BUNDLE = /^🧶️bundles\\/(?:[^/]+\\/)*[^/]+-[A-Za-z0-9_-]{8}\\.[a-z0-9]+$/u;
const sha = data =>'''),
('''  if(Object.keys(manifest).length!==expected.size || [...expected].some''', '''  const released=expected.size;
  const retained=Object.entries(manifest).filter(([,value])=>String(value).startsWith(RETAINED));
  for(const [name,value] of retained) {
    if(expected.has(name) || !HASHED_BUNDLE.test(name) || !/^[a-f0-9]{64}$/u.test(value.slice(RETAINED.length)))
      throw Error("invalid retained bundle: "+name);
  }
  if(Object.keys(manifest).length!==expected.size+retained.length || [...expected].some'''),
('''  actual.delete(".semio-pdf-pages.json");
''', '''  actual.delete(".semio-pdf-pages.json");
  for(const [name,value] of retained) expected.set(name,value.slice(RETAINED.length));
'''),
('''siteSha256:seal.sha256,files:expected.size};''', '''siteSha256:seal.sha256,files:released,retained:retained.length};'''))

edit(T / "verify-installed-pages-oracle.py",
('''    if set(actual)!=(set(expected)|{"CNAME"}): raise ValueError("checkout inventory mismatch")''', '''    retained={name:value[9:] for name,value in recorded.items() if isinstance(value,str) and value.startswith("retained:")}
    for name,value in retained.items():
        if name in expected or not re.fullmatch(r"🧶️bundles/(?:[^/]+/)*[^/]+-[A-Za-z0-9_-]{8}\\.[a-z0-9]+",name) or not re.fullmatch(r"[0-9a-f]{64}",value): raise ValueError("invalid retained bundle")
    if set(actual)!=(set(expected)|set(retained)|{"CNAME"}): raise ValueError("checkout inventory mismatch")'''),
('''    if recorded!={**expected,"CNAME":recorded["CNAME"]}: raise ValueError("manifest mismatch")''', '''    if {name:value for name,value in recorded.items() if name not in retained}!={**expected,"CNAME":recorded["CNAME"]}: raise ValueError("manifest mismatch")
    expected.update(retained)'''))

edit(T / "serve-pages-static.ts",
('''    for (const [name, digest] of Object.entries(declared)) {
      if (!publicPath(name) || typeof digest !== "string" || !/^[a-f0-9]{64}$/u.test(digest))''', '''    for (const [name, digest] of Object.entries(declared)) {
      if (!publicPath(name) || typeof digest !== "string" || !/^(?:retained:)?[a-f0-9]{64}$/u.test(digest))'''))

STRIP = '''Object.fromEntries(Object.entries({0}).map(([asset, digest]) => [asset, String(digest).replace(/^retained:/u, "")]))'''
edit(T / "verify-pages-http.mjs",
('''const inventory=JSON.parse(await fs.readFile(p.join(checkout,".semio-pdf-pages.json"),"utf8"));''', '''const recorded=JSON.parse(await fs.readFile(p.join(checkout,".semio-pdf-pages.json"),"utf8"));
const inventory=recorded && typeof recorded==="object" && !Array.isArray(recorded) ? ''' + STRIP.format("recorded") + ''' : undefined;'''),
('''[".otf","font/otf"]''', '''[".png","image/png"], [".otf","font/otf"]'''))
for name, variable in (("verify-deployed-pdf-edge.mjs", "inventory"), ("verify-pages-current-domain.mjs", "original")):
    path = T / name
    line = f'const {variable} = JSON.parse(await readFile(join(checkout, ".semio-pdf-pages.json"), "utf8"));'
    edit(path, (line, line.replace(f"const {variable}", "const recorded") + f"\nconst {variable} = " + STRIP.format("recorded") + ";"))
