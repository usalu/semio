#!/usr/bin/env python3
"""🧱️ Read-only check for a half-replicated tree: lists every name that live code imports or calls from a held code file but that the live version does not define.

It also lists what the Rust crates of the norm plugin need and do not find: manifests of path dependencies, module files and included files.

usage: python3 -I held-breaks.py [repository root] [--keys file]. `--keys` writes one stable line per break, for comparing two runs. Writes nothing else into the repository."""
import collections, hashlib, json, os, re, shutil, subprocess, sys, tempfile
from pathlib import Path

ARGS = sys.argv[1:]
KEYS = Path(ARGS.pop(ARGS.index("--keys") + 1)) if "--keys" in ARGS else None
ARGS = [a for a in ARGS if a != "--keys"]
ROOT = Path(ARGS[0] if ARGS else "/Users/ueli/Documents/semio")
NORM = "✏️s/🔌️plugins/📕️norm"
EVENTS = ROOT / ".cache/f/conflicts/events.jsonl"
BLOBS = Path("/Volumes/semio-store/v1/blobs")
CODE = (".ts", ".tsx", ".mjs", ".js", ".mts")
SKIP = {"node_modules", "🗑️generated", "🤖️generated", "target", "🎯️target", "dist", "📤️dist", ".🧬semio", ".next", ".cache", "⚡️cache", "out"}

HELPER = r'''
const {createRequire}=require("node:module"),fs=require("node:fs");
const ts=createRequire(process.argv[2]+"/package.json")("typescript");
const out={};
let count=0;
for(const row of JSON.parse(fs.readFileSync(process.argv[3],"utf8"))){
 if(++count%200===0)globalThis.Bun?.gc(true);
 let text;try{text=fs.readFileSync(row.path,"utf8");}catch{continue;}
 const source=ts.createSourceFile(row.name,text,ts.ScriptTarget.Latest,false),exports=[],stars=[],imports=[];
 const names=(node,into)=>{if(!node)return;if(ts.isIdentifier(node))into.push(node.text);else for(const element of node.elements??[])if(element.name)names(element.name,into);};
 const modified=(node,kind)=>node.modifiers?.some(modifier=>modifier.kind===kind);
 for(const node of source.statements){
  if(ts.isExportDeclaration(node)){
   const spec=node.moduleSpecifier?.text;
   if(!node.exportClause)stars.push(spec);
   else if(ts.isNamespaceExport(node.exportClause))exports.push(node.exportClause.name.text);
   else for(const element of node.exportClause.elements){exports.push(element.name.text);if(spec)imports.push([spec,(element.propertyName??element.name).text,node.isTypeOnly||element.isTypeOnly]);}
  }else if(ts.isExportAssignment(node))exports.push("default");
  else if(modified(node,ts.SyntaxKind.ExportKeyword)){
   if(modified(node,ts.SyntaxKind.DefaultKeyword))exports.push("default");
   else if(ts.isVariableStatement(node))for(const declaration of node.declarationList.declarations)names(declaration.name,exports);
   else if(node.name)exports.push(node.name.text);
  }
  if(ts.isImportDeclaration(node)&&node.importClause){
   const clause=node.importClause,spec=node.moduleSpecifier.text;
   if(clause.name)imports.push([spec,"default",clause.isTypeOnly]);
   if(clause.namedBindings&&ts.isNamedImports(clause.namedBindings))for(const element of clause.namedBindings.elements)imports.push([spec,(element.propertyName??element.name).text,clause.isTypeOnly||element.isTypeOnly]);
  }
 }
 const literal=node=>{while(node&&(ts.isAwaitExpression(node)||ts.isParenthesizedExpression(node)||ts.isAsExpression(node)))node=node.expression;
  if(node&&ts.isCallExpression(node)&&node.arguments.length===1&&ts.isStringLiteralLike(node.arguments[0])&&(node.expression.kind===ts.SyntaxKind.ImportKeyword||ts.isCallExpression(node.expression)&&node.expression.expression.getText?.(source)==="createRequire"))return node.arguments[0].text;};
 const walk=node=>{
  if(ts.isVariableDeclaration(node)&&ts.isObjectBindingPattern(node.name)&&node.initializer){const spec=literal(node.initializer);if(spec)for(const element of node.name.elements)imports.push([spec,(element.propertyName??element.name).getText(source),false]);}
  if(ts.isPropertyAccessExpression(node)){const spec=literal(node.expression);if(spec&&node.name.text!=="then")imports.push([spec,node.name.text,false]);}
  ts.forEachChild(node,walk);
 };
 walk(source);
 out[row.key]={exports,stars,imports};
}
process.stdout.write(JSON.stringify(out));
'''

def digest(path):
    try: return hashlib.sha256(path.read_bytes()).hexdigest()
    except OSError: return None

def blob(sha):
    path = BLOBS / sha[:2] / sha
    return path if path.exists() else None

def held_files():
    last = {}
    with EVENTS.open(encoding="utf8") as lines:
        for line in lines:
            if '"path":"🧰️' in line:
                row = json.loads(line)
                last[row["path"]] = row
    return {p: r for p, r in last.items() if r["held"] and digest(ROOT / p) != r["sha256"]}

def live_code():
    for folder, folders, files in os.walk(ROOT / "🧰️framework"):
        folders[:] = [f for f in folders if f not in SKIP]
        for name in files:
            yield os.path.relpath(os.path.join(folder, name), ROOT)

def packages(paths):
    table = {}
    for path in paths:
        if not path.endswith("/package.json"): continue
        try: manifest = json.loads((ROOT / path).read_text(encoding="utf8"))
        except (OSError, ValueError): continue
        name, folder = manifest.get("name"), os.path.dirname(path)
        if not name: continue
        exports = manifest.get("exports") or manifest.get("module") or manifest.get("main")
        if isinstance(exports, str): exports = {".": exports}
        for key, target in (exports or {}).items():
            while isinstance(target, dict): target = target.get("import") or target.get("default") or next(iter(target.values()), None)
            if isinstance(target, str): table[name + key[1:]] = os.path.normpath(os.path.join(folder, target))
    return table

def parse(entries):
    bun = shutil.which("bun") or str(next(Path.home().glob("Library/Caches/semio/runtimes/bun/*/bun")))
    with tempfile.TemporaryDirectory() as scratch:
        helper, listing = Path(scratch, "parse.js"), Path(scratch, "list.json")
        helper.write_text(HELPER, encoding="utf8")
        listing.write_text(json.dumps(entries), encoding="utf8")
        return json.loads(subprocess.run([bun, str(helper), str(ROOT), str(listing)], check=True, capture_output=True, cwd=scratch).stdout)

RUST_ITEM = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:async|const|unsafe|extern\s+\"C\")\s+)*(?:fn|struct|enum|trait|type|const|static|mod|union|macro_rules!)\s+([A-Za-z_]\w*)", re.M)
RUST_PUB = re.compile(r"^\s*pub(?:\([^)]*\))?\s+(?:(?:async|const|unsafe|extern\s+\"C\")\s+)*(?:fn|struct|enum|trait|type|const|static|mod|union)\s+([A-Za-z_]\w*)", re.M)
RUST_FIELD = re.compile(r"^\s*pub(?:\([^)]*\))?\s+([a-z_]\w*)\s*:", re.M)

def rust_names(text):
    return set(RUST_ITEM.findall(text)) | set(RUST_FIELD.findall(text))

def strip_rust(text):
    return re.sub(r'//[^\n]*|/\*.*?\*/|"(?:\\.|[^"\\])*"', " ", text, flags=re.S)

def manifest_parts(text):
    """🧾️ The tables of a manifest as (header, body) pairs."""
    pieces = re.split(r"(?m)^\s*\[\[?([^\]]+)\]\]?\s*$", text)
    return [("", pieces[0]), *zip(pieces[1::2], pieces[2::2])]

PATH_KEY = re.compile(r'\bpath\s*=\s*"([^"]+)"')
USES_WORKSPACE = re.compile(r"\bworkspace\s*=\s*true")

def dependencies(text):
    for header, body in manifest_parts(text):
        header = header.replace('"', "").strip()
        table = re.search(r"(?:^|\.)((?:dev-|build-)?dependencies)(?:\.([\w-]+))?$", header)
        if not table: continue
        shared = header.startswith("workspace.")
        if table.group(2):
            yield shared, table.group(2), body
        else:
            for name, value in re.findall(r"(?m)^\s*([\w-]+)((?:\.workspace)?\s*=.*)$", body):
                yield shared, name, value.lstrip(".")

def norm_closure():
    """🕸️ Every manifest the norm crates reach through path and workspace dependencies, and the missing ones."""
    shared = {}
    for workspace in (ROOT / "Cargo.toml", ROOT / "🧰️framework/Cargo.toml"):
        if not workspace.exists(): continue
        for is_shared, name, body in dependencies(workspace.read_text(encoding="utf8")):
            found = PATH_KEY.search(body)
            if is_shared and found: shared.setdefault(name, Path(os.path.normpath(workspace.parent / found.group(1))))
    queue = [Path(folder) for folder, folders, files in os.walk(ROOT / NORM) if "Cargo.toml" in files]
    seen, missing = set(), []
    while queue:
        folder = queue.pop()
        if folder in seen: continue
        seen.add(folder)
        for is_shared, name, body in dependencies((folder / "Cargo.toml").read_text(encoding="utf8")):
            if is_shared: continue
            found = PATH_KEY.search(body)
            target = Path(os.path.normpath(folder / found.group(1))) if found else shared.get(name) if USES_WORKSPACE.search(body) else None
            if target is None: continue
            if (target / "Cargo.toml").exists(): queue.append(target)
            else: missing.append(("manifest", target / "Cargo.toml", folder / "Cargo.toml"))
    return seen, missing

MODULE = re.compile(r'(?m)^[ \t]*(?:#\[path\s*=\s*"([^"]+)"\][ \t\n]*)?(?:pub(?:\([^)]*\))?[ \t]+)?mod[ \t]+(\w+)[ \t]*;')
INCLUDED = re.compile(r'\b(?:include|include_str|include_bytes)!\(\s*"([^"]+)"')

def missing_sources(packages_):
    """🗂️ Follows every crate root through its modules and included files; a module inside an inline module can read as missing, which a comparison of two runs absorbs."""
    queue, seen, missing = [], set(), []
    for folder in packages_:
        text = (folder / "Cargo.toml").read_text(encoding="utf8")
        roots = [PATH_KEY.search(body).group(1) for header, body in manifest_parts(text) if header.strip() in ("lib", "bin") and PATH_KEY.search(body)]
        for entry in roots or ["src/lib.rs"]:
            path = Path(os.path.normpath(folder / entry))
            if path.exists(): queue.append((path, True))
            elif roots: missing.append(("crate root", path, folder / "Cargo.toml"))
    while queue:
        file, is_root = queue.pop()
        if file in seen or file.suffix != ".rs": continue
        seen.add(file)
        text = re.sub(r"(?m)^\s*//.*$", "", file.read_text(encoding="utf8", errors="replace"))
        own = file.parent if is_root or file.name in ("mod.rs", "lib.rs", "main.rs", "🦀️.rs") else file.parent / file.stem
        for explicit, name in MODULE.findall(text):
            options = [file.parent / explicit, own / explicit] if explicit else [own / f"{name}.rs", own / name / "mod.rs", file.parent / f"{name}.rs"]
            found = next((Path(os.path.normpath(o)) for o in options if o.exists()), None)
            if found: queue.append((found, bool(explicit)))
            else: missing.append(("module", Path(os.path.normpath(options[0])), file))
        for target in INCLUDED.findall(text):
            path = Path(os.path.normpath(file.parent / target))
            if not path.exists(): missing.append(("included file", path, file))
    return len(seen), missing

def main():
    held = held_files()
    paths = list(live_code())
    table = packages(paths)
    code = [p for p in paths if p.endswith(CODE) and not p.endswith(".d.ts")]
    entries = [{"key": p, "name": p, "path": str(ROOT / p)} for p in code]
    for p, row in held.items():
        if p.endswith(CODE) and blob(row["sha256"]): entries.append({"key": "remote:" + p, "name": p, "path": str(blob(row["sha256"]))})
    parsed = parse(entries)

    def resolve(importer, spec):
        if spec.startswith("."):
            target = os.path.normpath(os.path.join(os.path.dirname(importer), spec))
        else:
            target = table.get(spec)
        return target if target in parsed else None

    cache = {}
    def exported(key, seen=()):
        if key in cache: return cache[key]
        module = parsed[key]
        names, open_ = set(module["exports"]), False
        for spec in module["stars"]:
            target = resolve(key.removeprefix("remote:"), spec)
            if target is None: open_ = True
            elif target not in seen:
                more, more_open = exported(target, (*seen, key))
                names |= more
                open_ |= more_open
        cache[key] = (names, open_)
        return cache[key]

    breaks = collections.defaultdict(set)
    for importer in code:
        if importer not in parsed: continue
        for spec, name, type_only in parsed[importer]["imports"]:
            target = resolve(importer, spec)
            if target is None or not (importer in held or target in held): continue
            names, open_ = exported(target)
            if name in names or open_: continue
            remote_target = "remote:" + target if "remote:" + target in parsed else target
            remote_importer = parsed.get("remote:" + importer)
            fix = "remote " + target if target in held and name in exported(remote_target)[0] else (
                "remote " + importer + " no longer imports it" if remote_importer and not any(n == name for _, n, _ in remote_importer["imports"]) else "neither version")
            breaks[(target, name, type_only, fix)].add(importer)

    print(f"held code files: {sum(p.endswith((*CODE, '.rs')) for p in held)} of {len(held)} held files")
    print(f"\n== script breaks (a live import of a name the target does not export): {len(breaks)}")
    for (target, name, type_only, fix), importers in sorted(breaks.items()):
        print(f"{'TYPE ' if type_only else 'LOAD '}{name}\n     missing in {target}\n     imported by {', '.join(sorted(importers))}\n     fixed by {fix}")

    rust = [p for p in paths if p.endswith(".rs")]
    texts = {p: strip_rust((ROOT / p).read_text(encoding="utf8", errors="replace")) for p in rust}
    defined = collections.Counter(name for p in rust for name in rust_names(texts[p]))
    words = {p: set(re.findall(r"[A-Za-z_]\w*", t)) for p, t in texts.items()}
    missing = []
    for p, row in sorted(held.items()):
        if not p.endswith(".rs") or not blob(row["sha256"]): continue
        remote = strip_rust(blob(row["sha256"]).read_text(encoding="utf8", errors="replace"))
        for name in sorted((set(RUST_PUB.findall(remote)) | set(RUST_FIELD.findall(remote))) - rust_names(texts.get(p, ""))):
            if defined[name]: continue
            users = [q for q in rust if q != p and name in words[q]]
            if users: missing.append((name, p, users))
    print(f"\n== Rust candidates (only the remote version defines the name, live files use the word): {len(missing)}")
    for name, p, users in missing:
        print(f"{name}\n     only in remote {p}\n     used by {', '.join(users[:4])}{' …' if len(users) > 4 else ''}")

    crates, manifests = norm_closure()
    files, sources = missing_sources(crates)
    absent = sorted({(kind, os.path.relpath(path, ROOT), os.path.relpath(by, ROOT)) for kind, path, by in manifests + sources})
    print(f"\n== missing for the norm crates ({len(crates)} packages, {files} source files read): {len(absent)}")
    for kind, path, by in absent:
        print(f"{kind} {path}\n     wanted by {by}")

    if KEYS:
        keys = [f"script {name} missing in {target}" for target, name, type_only, _ in breaks if not type_only]
        keys += [f"rust {name} only in remote {p}" for name, p, _ in missing]
        keys += [f"{kind} {path}" for kind, path, _ in absent]
        KEYS.write_text("".join(sorted(k + "\n" for k in set(keys))), encoding="utf8")

if __name__ == "__main__":
    main()
