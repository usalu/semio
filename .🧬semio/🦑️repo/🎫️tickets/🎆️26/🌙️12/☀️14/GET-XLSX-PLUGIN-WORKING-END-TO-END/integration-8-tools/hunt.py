"""🕵️ Lists what a compiler would refuse in the XLSX crates of a stage, by reading sources only. Candidates, not proof.
Usage: python -I hunt.py <stage> [section...]   sections: paths names private traits macros orphans"""
import collections, glob, json, os, re, sys, tomllib
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE + '/../split-base-tools')
from rust import mask, depth_at, uses, leaves

R = os.getcwd()
Z = '/private/tmp/claude-501/s/738254330466/scratchpad'
STAGE = sys.argv[1]
OLD = Z + '/integration-7'
BASELINE = '--all' not in sys.argv
PRIVATE_ONLY = None
WANT = set(a for a in sys.argv[2:] if a != '--all') or {'paths', 'names', 'private', 'traits', 'macros', 'orphans'}
X = '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx'

class Tree:
    def __init__(self, stage):
        self.stage = stage
        self.deleted = set(json.load(open(stage + '/stage.json', encoding='utf-8')).get('deletes', []))
        self.cache = {}
    def real(self, path):
        staged = f'{self.stage}/tree/{path}'
        if os.path.exists(staged):
            return staged
        return path if path not in self.deleted and os.path.exists(path) else None
    def read(self, path):
        if path not in self.cache:
            self.cache[path] = open(self.real(path), encoding='utf-8').read().replace('\r\n', '\n')
        return self.cache[path]
    def manifests(self):
        found = set()
        for top in (R, self.stage + '/tree'):
            for p in glob.glob(f'{top}/{X}/**/Cargo.toml', recursive=True):
                found.add(os.path.relpath(p, top))
        return sorted(found)

def visibility(text):
    text = (text or '').strip()
    return 'private' if not text else 'pub' if text == 'pub' else text[4:-1]

class Module:
    def __init__(self, name, parent, vis, file, test, crate):
        self.name, self.parent, self.vis, self.file, self.test, self.crate = name, parent, vis, file, test, crate
        self.items, self.uses, self.globs, self.mods, self.body = {}, {}, [], {}, ''
    def chain(self):
        return (self.parent.chain() if self.parent else []) + [self]
    def path(self):
        return '::'.join(m.name for m in self.chain())

ITEM = re.compile(r'(?m)^[ \t]*(pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+)?(?:unsafe\s+)?(?:const\s+(?=fn))?(?:extern\s+"[^"]*"\s+)?(fn|struct|enum|trait|const|static|type|union)\s+([A-Za-z_][A-Za-z_0-9]*)')
MOD = re.compile(r'(?m)^[ \t]*((?:#\[[^\n]*\]\s*\n[ \t]*)*)(pub(?:\([^)]*\))?\s+)?mod\s+([a-z_0-9]+)\s*([;{])')

def parse(tree, module, text, file, mods):
    keep, masked = mask(text, keep_strings=True), mask(text)
    mods.append(module)
    spans = []
    for h in MOD.finditer(keep):
        if depth_at(masked, h.start()) != 0:
            continue
        attrs, name = h.group(1), h.group(3)
        child = Module(name, module, visibility(h.group(2)), file, module.test or 'cfg(test)' in attrs, module.crate)
        module.mods[name] = child
        given = re.search(r'#\[path\s*=\s*"([^"]+)"\]', attrs)
        if h.group(4) == '{':
            k, level = h.end() - 1, 0
            while True:
                level += {'{': 1, '}': -1}.get(masked[k], 0)
                if not level:
                    break
                k += 1
            spans.append((h.start(), k + 1))
            parse(tree, child, text[h.end():k], file, mods)
        else:
            spans.append((h.start(), h.end()))
            folder = os.path.dirname(file)
            target = os.path.normpath(os.path.join(folder, given.group(1))) if given else f'{folder}/{name}.rs'
            if not given and not tree.real(target):
                target = f'{folder}/{name}/mod.rs'
            if tree.real(target):
                child.file = target
                parse(tree, child, tree.read(target), target, mods)
            else:
                module.items.setdefault('!missing ' + target, 'private')
    own = text
    for a, b in sorted(spans, reverse=True):
        own = own[:a] + re.sub(r'[^\n]', ' ', own[a:b]) + own[b:]
    module.body = own
    om = mask(own)
    for h in ITEM.finditer(om):
        if depth_at(om, h.start()) == 0:
            module.items[h.group(3)] = visibility(h.group(1))
    for h in re.finditer(r'\b(macro_rules)!\s*([a-z_0-9]+)', om):
        module.items[h.group(2) + '!'] = 'crate'
    for h in re.finditer(r'app_labels!\s*\{[^{]*?pub struct (\w+)', om):
        module.items[h.group(1)] = 'pub'
    for h in re.finditer(r'transient_root!\s*\{\s*state:\s*\w+,\s*mutation:\s*(\w+),\s*diff:\s*(\w+)', om):
        module.items[h.group(1)] = module.items[h.group(2)] = 'pub'
    for h in re.finditer(r'window_transient_owners!\s*\{.*?windows:\s*\{(.*?)\}', om, re.S):
        for owner in re.findall(r'(\w+)\s*=>', h.group(1)) + ['register', 'from_snapshot', 'current', 'addressed']:
            module.items[owner] = 'pub'
    for a, b, _, _, vis, spec in uses(own):
        if depth_at(om, a) != 0:
            continue
        for segs, alias in leaves(spec):
            if segs[-1] == '*':
                module.globs.append((segs[:-1], visibility(vis)))
                continue
            if segs[-1] == 'self':
                segs = segs[:-1]
            module.uses[alias or segs[-1]] = (segs, visibility(vis))

class Workspace:
    def __init__(self, stage):
        self.tree = Tree(stage)
        self.crates, self.modules, self.deps, self.manifest = {}, [], {}, {}
        for manifest in self.tree.manifests():
            doc = tomllib.loads(self.tree.read(manifest))
            if 'package' not in doc:
                continue
            name = doc['package']['name'].replace('-', '_')
            home = os.path.dirname(manifest)
            lib = os.path.normpath(os.path.join(home, doc.get('lib', {}).get('path', 'src/lib.rs')))
            if not self.tree.real(lib):
                continue
            def library(dep, spec):
                folder = os.path.normpath(os.path.join(home, spec['path'])) if isinstance(spec, dict) and 'path' in spec else None
                if folder and self.tree.real(folder + '/Cargo.toml'):
                    named = tomllib.loads(self.tree.read(folder + '/Cargo.toml')).get('lib', {}).get('name')
                    if named:
                        return named
                return 'pack' if dep == 'semio-framework-pack' else dep.replace('-', '_')
            def names(table):
                found = dict(doc.get(table, {}))
                for target in doc.get('target', {}).values():
                    found.update(target.get(table, {}))
                return {library(n, spec) for n, spec in found.items()}
            self.deps[name] = (names('dependencies'), names('dev-dependencies'), names('build-dependencies'))
            self.manifest[name] = manifest
            roots = [(name, lib, False)] + [(f'{name}#{t["name"]}', os.path.normpath(os.path.join(home, t['path'])), True) for t in doc.get('test', [])]
            for key, file, test in roots:
                if not self.tree.real(file):
                    continue
                root = Module(key, None, 'pub', file, test, name)
                parse(self.tree, root, self.tree.read(file), file, self.modules)
                self.crates[key] = root

    def allowed(self, owner, vis, at):
        """Whether an item of module `owner` with visibility `vis` is visible from module `at`."""
        if vis == 'pub':
            return True
        if vis == 'crate':
            return owner.chain()[0] is at.chain()[0]
        limit = owner.parent if vis == 'super' and owner.parent else owner
        return limit in at.chain()

    def lookup(self, mod, segs, at=None, seen=frozenset()):
        """('mod', m) | ('item', m, name) | ('ext', head) | ('err', why)"""
        at = at or mod
        head, rest = segs[0], segs[1:]
        if head == 'crate':
            cur = mod.chain()[0]
        elif head == 'super':
            cur = mod.parent
            while rest and rest[0] == 'super' and cur:
                cur, rest = cur.parent, rest[1:]
            if cur is None:
                return ('err', 'above the crate root')
        elif head == 'self':
            cur = mod
        else:
            found = self.member(mod, head, at, seen) if (mod, head) not in seen else None
            if found and found != 'private' and found[0] == 'mod':
                cur = found[1]
            elif found and found != 'private':
                return found if not rest else ('ext', head)
            elif head in self.crates:
                cur = self.crates[head]
            else:
                return ('ext', head)
        for i, seg in enumerate(rest):
            found = self.member(cur, seg, at, seen)
            if found is None:
                return ('err', f'no {seg} in {cur.path()}')
            if found == 'private':
                return ('err', f'{seg} in {cur.path()} is private')
            if found[0] == 'mod':
                cur = found[1]
                continue
            return found
        return ('mod', cur)

    def member(self, cur, name, at, seen):
        if name in cur.mods:
            return ('mod', cur.mods[name]) if self.allowed(cur, cur.mods[name].vis, at) else 'private'
        if name in cur.items:
            return ('item', cur, name) if self.allowed(cur, cur.items[name], at) else 'private'
        if name in cur.uses:
            segs, vis = cur.uses[name]
            if not self.allowed(cur, vis, at):
                return 'private'
            if (cur, name) in seen:
                return ('ext', name)
            if segs == (name,):
                return ('ext', name) if name not in self.crates else ('mod', self.crates[name])
            found = self.lookup(cur, segs, cur, seen | {(cur, name)})
            return None if found[0] == 'err' else found
        outside = None
        for segs, vis in cur.globs:
            if not self.allowed(cur, vis, at) or (cur, segs, '*') in seen:
                continue
            found = self.lookup(cur, segs, cur, seen | {(cur, segs, '*')})
            if found[0] == 'mod':
                inner = self.member(found[1], name, cur, seen | {(cur, segs, '*')})
                if inner not in (None, 'private'):
                    return inner
            elif found[0] == 'ext':
                outside = ('ext', name)
        return outside

    def scope(self, mod, at=None, seen=frozenset()):
        """Names a module offers to `at`, with the module paths of globs that leave the XLSX crates."""
        at = at or mod
        names, outside = {}, set()
        for segs, vis in mod.globs:
            if not self.allowed(mod, vis, at) or (mod, segs) in seen:
                continue
            found = self.lookup(mod, segs)
            if found[0] == 'mod':
                inner, more = self.scope(found[1], mod, seen | {(mod, segs)})
                names.update(inner)
                outside |= more
            else:
                outside.add('::'.join(segs))
        for n, m in mod.mods.items():
            if self.allowed(mod, m.vis, at):
                names[n] = ('mod', n)
        for n, vis in mod.items.items():
            if self.allowed(mod, vis, at):
                names[n] = ('item', n)
        for n, (segs, vis) in mod.uses.items():
            if self.allowed(mod, vis, at):
                names[n] = ('use', '::'.join(segs))
        return names, outside

def short(path):
    return path.replace(X + '/🏅️standards/🔖️ecma-376/🪆️subsets/', '')

def code_of(module):
    """The module body with use statements blanked."""
    text = mask(module.body)
    for a, b, *_ in reversed(uses(module.body)):
        if depth_at(text, a) == 0:
            text = text[:a] + re.sub(r'[^\n]', ' ', text[a:b]) + text[b:]
    return text

W = Workspace(STAGE)
split = {f[len(STAGE) + 6:] for f in glob.glob(STAGE + '/tree/**/*.rs', recursive=True)}
PATH = re.compile(r'(?<![A-Za-z0-9_:$.\'])((?:crate|super|self|[a-z_][A-Za-z_0-9]*)(?:::[A-Za-z_][A-Za-z_0-9]*)+)')
STD = {'std', 'core', 'alloc', 'u8', 'u16', 'u32', 'u64', 'u128', 'usize', 'i8', 'i16', 'i32', 'i64', 'i128', 'isize', 'f32', 'f64', 'str', 'char', 'bool'}

def local_names(body):
    """Everything a body may bind itself: nested items and imports, patterns, parameters, generics."""
    m = mask(body)
    out = set(re.findall(r'\b(?:fn|struct|enum|const|static|type|trait|union|mod)\s+([A-Za-z_]\w*)', m))
    out |= set(re.findall(r'\bmacro_rules!\s*(\w+)', m))
    for *_, spec in uses(body):
        for segs, alias in leaves(spec):
            out.add(alias or (segs[-2] if segs[-1] == 'self' else segs[-1]))
    for h in re.finditer(r'\b(?:impl|fn\s+\w+|struct\s+\w+|enum\s+\w+|trait\s+\w+|for|type\s+\w+)\s*<((?:[^<>]|<(?:[^<>]|<[^<>]*>)*>)*)>', m):
        out |= set(re.findall(r'(?:^|,)\s*(?:const\s+)?([A-Za-z_]\w*)', h.group(1)))
    for h in re.finditer(r'\blet\s+([^=;]+?)(?:=|;)', m):
        out |= set(re.findall(r'\b([a-z_]\w*)\b', h.group(1)))
    for h in re.finditer(r'\bfor\s+([^{;]+?)\s+in\b', m):
        out |= set(re.findall(r'\b([a-z_]\w*)\b', h.group(1)))
    for h in re.finditer(r'\|([^|{};]*)\|', m):
        out |= set(re.findall(r'\b([a-z_]\w*)\b', h.group(1)))
    out |= set(re.findall(r'\b([a-z_]\w*)\s*:(?!:)', m))
    out |= set(re.findall(r'\b([a-z_]\w*)\s+@', m))
    for h in re.finditer(r'(?:\(|\[|\{|,|\||=>)\s*(?:ref\s+)?(?:mut\s+)?([a-z_]\w*)\s*(?=[,)\]}])', m):
        out.add(h.group(1))
    return out

PRELUDE = set('Some None Ok Err Vec String Box Option Result Default Clone Copy Debug PartialEq Eq PartialOrd Ord Hash Iterator IntoIterator DoubleEndedIterator ExactSizeIterator Extend From Into TryFrom TryInto AsRef AsMut Drop Fn FnMut FnOnce Send Sync Sized Unpin ToString ToOwned FromIterator Self drop true false format vec matches assert assert_eq assert_ne write writeln unreachable panic concat include_str include_bytes env debug_assert debug_assert_eq println eprintln print todo unimplemented cfg line column file stringify thread_local dbg option_env compile_error include AsyncFn AsyncFnMut Future IntoFuture'.split())
KEYWORDS = set('as async await break const continue crate dyn else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while yield macro_rules union'.split())

def paths_report():
    out = []
    for mod in W.modules:
        lib_deps, dev_deps, _ = W.deps[mod.crate]
        allowed = lib_deps | (dev_deps if mod.test else set()) | {mod.crate if mod.test else ''}
        externs = set(re.findall(r'\bextern crate (\w+) as (\w+);', mask(mod.chain()[0].body)))
        everywhere = {alias: name for name, alias in externs}
        def check(segs, what):
            found = W.lookup(mod, segs)
            if found[0] == 'err' and segs[0] in everywhere:
                return
            if found[0] == 'err':
                out.append(f'{short(mod.file)} [{mod.path()}] {what} {"::".join(segs)}: {found[1]}')
                return
            head = segs[0]
            if head == 'semio_framework_pack':
                out.append(f'{short(mod.file)} [{mod.path()}] {what} {"::".join(segs)}: the library of semio-framework-pack is `pack`')
            if head.startswith('semio_') or head in ('serde_json', 'serde', 'calamine', 'zip', 'quick_xml'):
                if head not in allowed and head not in mod.uses and head not in mod.mods:
                    out.append(f'{short(mod.file)} [{mod.path()}] {what} {"::".join(segs)}: {head} is no {"dev-" if mod.test else ""}dependency of {mod.crate}')
        for name, (segs, _) in mod.uses.items():
            check(segs, 'use')
        for segs, _ in mod.globs:
            check(segs, 'use *')
        code = code_of(mod)
        for h in PATH.finditer(code):
            segs = tuple(h.group(1).split('::'))
            check(segs, 'path')
            head = segs[0]
            if head not in ('crate', 'super', 'self') and head not in STD and head not in everywhere and not head.startswith('semio_'):
                names, outside = W.scope(mod)
                if head not in names and head not in local_names(mod.body) and head not in lib_deps | dev_deps and not outside:
                    out.append(f'{short(mod.file)} [{mod.path()}] head {h.group(1)}: {head} is not in scope')
        for name in mod.items:
            if name.startswith('!missing '):
                out.append(f'{short(mod.file)}: module file missing {name[9:]}')
    return out

def names_report():
    out = []
    for mod in W.modules:
        code = code_of(mod)
        names, outside = W.scope(mod)
        local = local_names(mod.body)
        root_macros = {n for m in W.modules if m.chain()[0] is mod.chain()[0] for n in m.items if n.endswith('!')}
        lost = {}
        for h in re.finditer(r'(?<![A-Za-z0-9_$\'])([A-Za-z_]\w*)', code):
            n = h.group(1)
            if n in KEYWORDS or n in PRELUDE or n in STD or n in names or n in local or len(n) == 1:
                continue
            before, after = code[max(0, h.start() - 2):h.start()], code[h.end():h.end() + 2]
            if before.endswith('::') or (before.endswith('.') and not before.endswith('..')):
                continue
            if after.startswith(':') and after != '::':
                continue
            if code[:h.start()].rstrip().endswith('#['):
                continue
            if code.rfind('#[', 0, h.start()) > code.rfind(']', 0, h.start()):
                continue
            macro = after.startswith('!') and after != '!='
            typeish = n[0].isupper()
            called = after.startswith('(') or after == '::' or after.startswith('<')
            if macro and n + '!' in root_macros:
                continue
            if not (macro or typeish or called):
                continue
            if after == '::' and (n in W.deps[mod.crate][0] | W.deps[mod.crate][1] or n.startswith('semio_')):
                continue
            lost.setdefault(n + ('!' if macro else ''), code.count('\n', 0, h.start()) + 1)
        if lost:
            out.append(f'{short(mod.file)} [{mod.path()}] not in scope{" (external globs: " + ", ".join(sorted(outside)) + ")" if outside else ""}: {" ".join(f"{n}@{l}" for n, l in sorted(lost.items()))}')
    return out

def private_index(workspace):
    """Private fields and inherent methods by (crate, name) with their type and module."""
    fields, methods, structs = collections.defaultdict(set), collections.defaultdict(set), {}
    public = set()
    for mod in workspace.modules:
        m = mask(mod.body)
        for h in re.finditer(r'(?m)^[ \t]*(?:pub(?:\([^)]*\))?\s+)?struct\s+(\w+)(?:<[^>{;(]*>)?\s*(?:where[^{;]*)?([{(])', m):
            if depth_at(m, h.start()):
                continue
            close = {'{': '}', '(': ')'}[h.group(2)]
            k, level = h.end() - 1, 0
            while k < len(m):
                level += {h.group(2): 1, close: -1}.get(m[k], 0)
                if not level:
                    break
                k += 1
            body = m[h.end():k]
            if h.group(2) == '{':
                for f in re.finditer(r'(?m)(?:^|,|\{)\s*(?:#\[[^\]]*\]\s*)*(pub(?:\([^)]*\))?\s+)?([a-z_]\w*)\s*:(?!:)', body):
                    if visibility(f.group(1)) != 'pub':
                        fields[(mod.crate, f.group(2))].add((h.group(1), mod, visibility(f.group(1))))
                        structs.setdefault(h.group(1), set()).add(mod.crate)
                    else:
                        public.add(f.group(2))
        for h in re.finditer(r'(?m)^impl(?:<[^{]*?>)?\s+((?:[\w]+::)*(\w+))(?:<[^{]*?>)?\s*(?:where[^{]*)?\{', m):
            if ' for ' in h.group(0):
                continue
            k, level = h.end() - 1, 0
            while k < len(m):
                level += {'{': 1, '}': -1}.get(m[k], 0)
                if not level:
                    break
                k += 1
            body = m[h.end():k]
            for f in re.finditer(r'(?m)^\s*(pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:const\s+)?(?:unsafe\s+)?(?:fn|const|type)\s+(\w+)', body):
                if depth_at(body, f.start()):
                    continue
                if visibility(f.group(1)) != 'pub':
                    methods[(mod.crate, f.group(2))].add((h.group(2), mod, visibility(f.group(1))))
                else:
                    public.add(f.group(2))
    return fields, methods, structs, public

OLD_PRIVATE = None

def reachable_before(mod, types, name, label):
    """Whether the file of `mod` could use the private member before the splits: it sat below the module that declares it."""
    global OLD_PRIVATE
    if OLD_PRIVATE is None:
        old = Workspace(OLD)
        by_file = collections.defaultdict(list)
        for m in old.modules:
            by_file[m.file].append(m)
        OLD_PRIVATE = old, by_file, private_index(old)
    old, by_file, (fields, methods, _, _) = OLD_PRIVATE
    owners = [(t, m, v) for (_, n), found in (fields if label == 'field' else methods).items() if n == name for t, m, v in found if t in types]
    accessors = by_file.get(mod.file) or [m for m in old.modules if '/✏️editor/' in m.file]
    return any(old.allowed(owner, vis, at) for _, owner, vis in owners for at in accessors)

def private_members():
    """Private fields and inherent methods by defining crate that another crate uses and could use before."""
    fields, methods, structs, public = private_index(W)
    out = set()
    for mod in W.modules:
        if mod.file not in split:
            continue
        m = code_of(mod)
        own = {n for (c, n) in list(fields) + list(methods) if c == mod.crate}
        deps = W.deps[mod.crate][0] | W.deps[mod.crate][1]
        for table, patterns, label in ((fields, (r'\.\s*%s\b(?!\s*\()',), 'field'), (methods, (r'\.\s*%s\s*(?:::<[^>]*>)?\(', r'\b(?:%s)::%%s\b'), 'method')):
            for (crate, name), owners in table.items():
                if crate == mod.crate or crate not in deps or name in own:
                    continue
                types = sorted({t for t, _, _ in owners})
                mentioned = [t for t in types if re.search(r'\b%s\b' % t, m)]
                regexes = [patterns[0] % name] + [r'\b%s::%s\b' % (t, name) for t in types if label == 'method']
                for rx in regexes:
                    if re.search(rx, m):
                        if name in public and not mentioned:
                            continue
                        if not reachable_before(mod, set(types), name, label):
                            continue
                        out.add(f'{short(mod.file)} [{mod.crate[-24:]}] private {label} {"/".join(types)}.{name} of {crate[-24:]}' + ('' if mentioned else ' (type not named)'))
                        break
        for t, crates in structs.items():
            if mod.crate not in crates and any(c in deps for c in crates) and t not in mod.items and re.search(r'(?<![\w>] )(?<![\w:])%s\s*\{(?!\s*\n\s*(?:///|fn|pub))' % t, m) and t in W.scope(mod)[0]:
                if not re.search(r'(?:struct|enum|impl(?:<[^>]*>)?|for|->)\s+%s\s*\{' % t, m) and reachable_before(mod, {t}, next(n for (c, n), found in fields.items() if any(x[0] == t for x in found)), 'field'):
                    out.add(f'{short(mod.file)} [{mod.crate[-24:]}] struct literal or pattern of {t}, which has private fields')
    return sorted(out)

def trait_methods():
    found = collections.defaultdict(set)
    tops = [R + '/🧰️framework', R + '/✏️s/🔌️plugins/🗄️stdio']
    for top in tops:
        for d, ds, names in os.walk(top):
            ds[:] = [x for x in ds if x not in ('node_modules', 'target', '🗑️generated', '🧪️tests')]
            for n in names:
                if not n.endswith('.rs'):
                    continue
                text = open(os.path.join(d, n), encoding='utf-8', errors='ignore').read()
                if 'trait ' not in text:
                    continue
                m = mask(text)
                for h in re.finditer(r'\btrait\s+(\w+)[^;{]*\{', m):
                    k, level = h.end() - 1, 0
                    while k < len(m):
                        level += {'{': 1, '}': -1}.get(m[k], 0)
                        if not level:
                            break
                        k += 1
                    found[h.group(1)] |= set(re.findall(r'\bfn\s+(\w+)', m[h.end():k]))
    return found

def traits_report():
    """Traits a file saw before the splits, no longer sees, and whose methods it still calls."""
    if STAGE == OLD:
        return []
    old = Workspace(OLD)
    methods = trait_methods()
    before = collections.defaultdict(dict)
    unnamed = collections.defaultdict(set)
    for mod in old.modules:
        before[mod.file].update(old.scope(mod)[0])
        for chain in mod.chain()[:1] + [mod]:
            for *_, spec in uses(chain.body):
                for segs, alias in leaves(spec):
                    if alias == '_':
                        unnamed[mod.file].add(segs[-1])
    everything = {}
    for mod in old.modules:
        if '/✏️editor/' in mod.file:
            everything.update(old.scope(mod)[0])
    out = set()
    for mod in W.modules:
        if mod.file not in split:
            continue
        seen = before.get(mod.file, everything if '/✏️editor/' in mod.file else {})
        names, _ = W.scope(mod)
        inner = set()
        for *_, spec in uses(mod.body):
            for segs, alias in leaves(spec):
                inner.add(segs[-1] if alias in (None, '_') else alias)
        lost = {n for n in seen if n in methods and n not in names and n not in inner} | (unnamed.get(mod.file, set()) - inner - set(names))
        m = code_of(mod)
        for trait in lost:
            called = sorted(x for x in methods.get(trait, ()) if re.search(r'(?:\.|\b%s::)%s\s*(?:::<[^>]*>)?\(' % (trait, x), m))
            if called and trait not in mod.items:
                out.add(f'{short(mod.file)} [{mod.path()[-60:]}] lost trait {trait}, calls {" ".join(called)}')
    return sorted(out)

def macro_report():
    """Every macro and derive used in the split crates, with the crates its expansion names."""
    rules, derives = {}, {}
    for d, ds, names in os.walk(R + '/🧰️framework'):
        ds[:] = [x for x in ds if x not in ('node_modules', 'target', '🗑️generated')]
        for n in names:
            if not n.endswith('.rs'):
                continue
            text = open(os.path.join(d, n), encoding='utf-8', errors='ignore').read()
            for h in re.finditer(r'\bmacro_rules!\s*(\w+)\s*\{', text):
                m = mask(text)
                k, level = h.end() - 1, 0
                while k < len(m):
                    level += {'{': 1, '}': -1}.get(m[k], 0)
                    if not level:
                        break
                    k += 1
                rules.setdefault(h.group(1), '')
                rules[h.group(1)] += text[h.end():k]
            if 'proc_macro_derive' in text:
                folder_text = ''.join(open(os.path.join(d, f), encoding='utf-8', errors='ignore').read() for f in names if f.endswith('.rs'))
                for name in re.findall(r'proc_macro_derive\((\w+)', text):
                    derives[name] = folder_text
    def named(body, seen):
        code = mask(body)
        found = set(re.findall(r'(?<!\w)::\s*(semio_\w+)\b', code))
        if re.search(r'(?<![\w$:])pack::', code):
            found.add('pack')
        for inner in re.findall(r'\$crate(?:::\w+)*::(\w+)!', code) + re.findall(r'(?<![\w:])(\w+)!\s*[\{\(]', code):
            if inner in rules and inner not in seen:
                found |= named(rules[inner], seen | {inner})
        return found
    out, used = [], collections.defaultdict(set)
    for mod in W.modules:
        if mod.file not in split or mod.test:
            continue
        m = mask(mod.body)
        deps = W.deps[mod.crate][0]
        for macro in set(re.findall(r'(?<![\w])(\w+)!\s*[\(\{\[]', m)):
            if macro in rules and macro not in ('macro_rules',):
                for dep in named(rules[macro], {macro}):
                    if dep not in deps and dep != mod.crate:
                        used[(mod.crate, dep)].add(macro + '!')
        for group in re.findall(r'#\[derive\(([^)]*)\)\]', m):
            for item in group.split(','):
                name = item.strip().split('::')[-1]
                if name in derives:
                    emitted = set(re.findall(r'(?<!\w)::\s*(semio_\w+)\b', derives[name]))
                    for dep in emitted:
                        if dep not in deps and dep != mod.crate:
                            used[(mod.crate, dep)].add(f'derive {name}')
    return [f'{c}: {d} is named by {", ".join(sorted(who))} and is no dependency' for (c, d), who in sorted(used.items())]

def orphan_report():
    out = []
    for mod in W.modules:
        if mod.file not in split:
            continue
        m = mask(mod.body)
        for h in re.finditer(r'(?m)^[ \t]*(?:unsafe\s+)?impl\b', m):
            if depth_at(m, h.start()):
                continue
            head = m[h.end():m.find('{', h.end())]
            head = re.split(r'\bwhere\b', head)[0].strip()
            generics = set()
            if head.startswith('<'):
                level = 0
                for i, c in enumerate(head):
                    level += {'<': 1, '>': -1}.get(c, 0) if not (c == '>' and head[i - 1] == '-') else 0
                    if not level:
                        break
                generics = set(re.findall(r'(?:^|,)\s*(?:const\s+)?([A-Za-z_]\w*)', head[1:i]))
                head = head[i + 1:].strip()
            trait, _, target = head.rpartition(' for ') if ' for ' in head else ('', '', head)
            def local(text):
                text = text.strip().lstrip('&').replace('dyn ', '')
                path = tuple(re.match(r'(?:[\w]+::)*\w*', text).group(0).split('::'))
                if not path[0] or path[0] in generics:
                    return False
                found = W.lookup(mod, path)
                for _ in range(4):
                    if found[0] in ('item', 'mod'):
                        return found[1].chain()[0] is mod.chain()[0]
                    break
                return False
            arguments = re.findall(r'[\w:]+', trait[trait.find('<'):]) if '<' in trait else []
            if not trait and not local(target):
                out.append(f'{short(mod.file)} inherent impl of a type of another crate: {target}')
            elif trait and not local(target) and not local(trait.split('<')[0]) and not any(local(a) for a in arguments):
                out.append(f'{short(mod.file)} orphan: impl {trait} for {target}')
    return out

def normal(section, line):
    """The findings of one line as comparable keys: the crate and module names a split changes are removed."""
    file = line.split(' ', 1)[0].rstrip(':')
    if section == 'names':
        return [(section, file, n.split('@')[0]) for n in line.rsplit(': ', 1)[1].split()]
    text = re.sub(r' \[[^\]]*\]', '', line)
    text = re.sub(r'semio_s_artifact_stdio_xlsx_\w*?(?=::|\b)[\w:]*::', '', text)
    text = re.sub(r' in [\w:#]+', '', text)
    text = re.sub(r' of \S+', '', text)
    return [(section, text)]

def run(stage):
    global W, split, STAGE
    STAGE = stage
    W = Workspace(stage)
    split = {f[len(stage) + 6:] for f in glob.glob(stage + '/tree/**/*.rs', recursive=True)}
    found = {}
    for section, report in (('paths', paths_report), ('names', names_report), ('private', private_members), ('traits', traits_report), ('macros', macro_report), ('orphans', orphan_report)):
        if section in WANT:
            found[section] = sorted(set(report()))
    return found

now = run(STAGE)
before = run(OLD) if BASELINE else {}
for section, lines in now.items():
    seen = {k for l in before.get(section, []) for k in normal(section, l)}
    fresh = [l for l in lines if any(k not in seen for k in normal(section, l))]
    if section == 'names':
        fresh = [l.rsplit(': ', 1)[0] + ': ' + ' '.join(n for n in l.rsplit(': ', 1)[1].split() if normal(section, f'{l.split()[0]} : {n}')[0] not in seen) for l in fresh]
    print(f'## {section}: {len(fresh)} of {len(lines)} not in integration-7')
    print('\n'.join('  ' + l for l in fresh))
