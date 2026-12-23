"""🕵️ Static audit of every editor's agent-callable actions: missing EN/DE description, missing approval, undeclared arguments.

usage (from the repository root):
  python3 <T>/action-audit.py [--plugins <regex on folder name>] [--editor <regex on app label>] [--summary] [--json]

Roster and floor: the composed descriptors under 🌎️hub/🧩️compositions/*/🧩️component/🔣️.json. Current state: the Rust sources,
which add actions, descriptions, destructive marks and arguments made after the descriptors were composed. `args?` and `approval?`
are heuristics that need a reader.
"""
import argparse, collections, glob, json, os, re

PLUGINS = "✏️s/🔌️plugins"
FRAMEWORK = {"undo", "redo", "copy", "cut", "paste", "selectAll", "clearSelection", "interactionSelect", "interactionHover", "setSelectionMode", "setInteractionGranularity", "setActiveTool", "setActiveUtility", "commitCheckpoint", "createAlternative", "switchAlternative", "checkoutCheckpoint", "revertToCommand", "setHistoryCommandFilter", "noteShellCommand", "recordTutorial", "startIntroduction", "startTutorial", "focusWindow", "noMutation", "startWalkthrough", "setSelection"}
DESTRUCTIVE = re.compile(r"^(delete|remove|clear|reset|load|import|replace|discard|erase|purge|publish|send|share|overwrite|unlink|prune)(?![a-z])|(Delete|Remove|Clear|Import|Reset|Replace|Discard|Erase)(?![a-z])|^(setActiveExample|switchExample|loadExample|newDocument|saveAs|saveToPath|exportToPath)$|^load[A-Z]")
# Judged to need no approval: each adds content or swaps one entity's asset (a pick or an upsert), all reverted by undo.
ADDITIVE = {"importAssetRequest", "importFrames", "importVideo", "importRegistersCsvRequest", "importRegistersCsv", "replaceAsset", "replaceAssetRequest"}
# Judged not to be arguments of an agent: gesture phases and values the host injects into a call.
HOST_KEYS = {"phase", "reason", "windowid", "sourcerevision"}
GESTURE = re.compile(r"(Abort|Cancel|Hover|Preview|Drag|Pointer|Transient|Draft|Camera|Selection(Mode)?$|Filter|Search|Viewport)")


def strip_comments(text):
    out, i, n = [], 0, len(text)
    while i < n:
        c = text[i]
        if c == '"':
            j = i + 1
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            out.append(text[i : j + 1]); i = j + 1
        elif c == "'" and i + 2 < n and (text[i + 2] == "'" or text[i + 1] == "\\"):
            j = text.find("'", i + 2)
            out.append(text[i : j + 1]); i = j + 1
        elif text.startswith("//", i):
            j = text.find("\n", i); i = n if j < 0 else j
        else:
            out.append(c); i += 1
    return "".join(out)


def balanced(text, open_at):
    """The index just past the bracket matching the one at `open_at`, skipping strings."""
    depth, i, n = 0, open_at, len(text)
    while i < n:
        c = text[i]
        if c == '"':
            i += 1
            while i < n and text[i] != '"':
                i += 2 if text[i] == "\\" else 1
        elif c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return n


def split_args(body):
    parts, depth, last, i = [], 0, 0, 0
    while i < len(body):
        c = body[i]
        if c == '"':
            i += 1
            while i < len(body) and body[i] != '"':
                i += 2 if body[i] == "\\" else 1
        elif c in "([{<" and not (c == "<" and body[i - 1 : i] in (" ", "-", "=")):
            depth += 1
        elif c in ")]}>" and not (c == ">" and body[i - 1 : i] in ("-", "=")):
            depth -= 1
        elif c == "," and depth <= 0:
            parts.append(body[last:i].strip()); last = i + 1
        i += 1
    parts.append(body[last:].strip())
    return [p for p in parts if p]


def chain(text, end):
    """The `.name(args)` calls following the expression ending at `end`."""
    calls = []
    while True:
        m = re.compile(r"\s*\.\s*(?!action)([a-z_]+)\s*\(").match(text, end)
        if not m:
            m = re.compile(r"\s*\}\s*(?=\.)").match(text, end)
            if not m:
                return calls
            end = m.end(); continue
        end = balanced(text, m.end() - 1)
        calls.append((m.group(1), text[m.end() : end - 1]))


CONSTRUCTOR = re.compile(r"\b(?:ActionDefinition|CommandDefinition)::(?:new|new_catalog|bounded_catalog|resumable_framework)\s*\(")
BUILDERS = {"mutation": "mutation", "view_action": "view", "shell_action": "shell", "app_command": None, "mutation_command": "mutation", "view_command": "view", "shell_command": "shell"}
BUILDER = re.compile(r"\.(%s)\s*\(" % "|".join(BUILDERS))
MODIFIER = re.compile(r"\.(action_describe|action_destructive|action_args|command_args|action_audience)\s*\(")
HELPER = re.compile(r"\bfn\s+([a-z_0-9]+)\s*(?:<[^>]*>)?\s*\(\s*(?:mut\s+)?([a-z_]+)\s*:\s*(?:&\s*(?:'static\s+)?str|impl\s+(?:Into<String>|AsRef<str>)|String)")
ARG = re.compile(r"ActionArgDef(?:\s*::\s*[a-z_]+\s*\(|\s*\{\s*id\s*:)\s*(\"[^\"]*\"|[A-Z][A-Z0-9_]+)")
PREFIX_RULE = re.compile(r"\[([^\]]*)\]\s*\.iter\(\)\s*\.any\(\|(\w+)\|\s*\w+\.starts_with\(\2\)\)\s*\{[^}]*?CapabilityAudience::(Input|Chrome)")
CHAIN = re.compile(r'\.get\(\s*"\w+"\s*\)(?:\s*\.or_else\(\s*\|\|\s*[\w.]*\.get\(\s*"\w+"\s*\)\s*\))*')
ALIASES = re.compile(r'\b(\w+)\(\s*"\w+"\s*\)(?:\s*\.or_else\(\s*\|\|\s*\1\(\s*"\w+"\s*\)\s*\))+')
CONST = re.compile(r"const\s+([A-Z][A-Z0-9_]+)\s*:\s*&(?:'static\s+)?str\s*=\s*\"([^\"]*)\"")


class Facts:
    def __init__(self):
        self.declared = None
        self.kind = None
        self.palette = True
        self.audience = None
        self.described = False
        self.destructive = False
        self.args = set()


def attributes(facts, calls, consts, argument_lists):
    for name, body in calls:
        if name == "describe":
            facts.described = True
        elif name == "destructive":
            facts.destructive = True
        elif name in ("chrome", "input_event"):
            facts.audience = "chrome" if name == "chrome" else "input"
        elif name == "audience":
            facts.audience = body.rsplit("::", 1)[-1].strip().lower()
        elif name in ("with_in_palette", "in_palette") and body.strip() == "false":
            facts.palette = False
        elif name == "with_args":
            facts.args |= argument_ids(body, consts, argument_lists)


def argument_ids(body, consts, argument_lists):
    ids = {v.strip('"') if v.startswith('"') else consts.get(v, v) for v in ARG.findall(body)}
    for name in re.findall(r"\b([a-z_0-9]+)\s*\(", body):
        ids |= argument_lists.get(name, set())
    return ids


def read_sources(paths):
    return {p: strip_comments(open(p, encoding="utf-8", errors="ignore").read()) for p in paths}


def scan(sources):
    consts = {}
    for text in sources.values():
        consts.update(dict(CONST.findall(text)))
    argument_lists, helpers = collections.defaultdict(set), {}
    for text in sources.values():
        for m in re.finditer(r"\bfn\s+([a-z_0-9]+)\s*(?:<[^>]*>)?\s*\(", text):
            params_end = balanced(text, m.end() - 1)
            brace = text.find("{", params_end)
            if brace < 0:
                continue
            returns = text[params_end:brace]
            body = text[brace : balanced(text, brace)]
            if "ActionArgDef" in returns:
                argument_lists[m.group(1)] |= argument_ids(body, consts, {})
            head = HELPER.match(text, m.start())
            if head and re.search(r"ActionDefinition|CommandDefinition", returns) or head and re.search(r"(ActionDefinition|CommandDefinition)::", body) and "Self" in returns:
                facts = Facts()
                facts.described = bool(re.search(r"\.describe\s*\(|description\s*:\s*Some", body))
                facts.destructive = ".destructive()" in body
                facts.palette = not re.search(r"in_palette\s*:\s*false|in_palette\(false\)", body)
                if PREFIX_RULE.search(body):
                    pass
                elif ".chrome()" in body:
                    facts.audience = "chrome"
                elif ".input_event()" in body:
                    facts.audience = "input"
                elif a := re.search(r"CapabilityAudience::(Input|Chrome|Agent)", body):
                    facts.audience = a.group(1).lower()
                kind = re.search(r"ActionKind::(\w+)", body)
                facts.kind = kind.group(1).lower() if kind else None
                helpers[m.group(1)] = facts
    found = collections.defaultdict(Facts)

    def resolve(token, text, at):
        token = token.strip()
        if m := re.fullmatch(r'"([^"]*)"(?:\s*\.\s*(?:into|to_string|to_owned)\(\))?', token):
            return [m.group(1)]
        if re.fullmatch(r"(?:\w+::)*[A-Z][A-Z0-9_]+", token):
            *qualifier, name = token.split("::")
            if not qualifier:
                local = dict(CONST.findall(text))
                return [local[name]] if name in local else [consts[name]] if name in consts else []
            stem = qualifier[-1].replace("_", "-")
            owned = [v for p, other in sources.items() if stem in p or re.search(r"\bmod\s+%s\b" % qualifier[-1], other) for n, v in CONST.findall(other) if n == name]
            return owned or [v for other in sources.values() for n, v in CONST.findall(other) if n == name]
        if re.fullmatch(r"[*&]?[a-z_]+", token):
            loops = [m for m in re.finditer(r"\bfor\s+(\([^)]*\)|[a-z_]+)\s+in\s+", text[:at]) if token.lstrip("*&") in re.findall(r"[a-z_]+", m.group(1))]
            if loops:
                start = loops[-1].end()
                iterable = text[start : text.find("{", start)]
                if "[" in iterable:
                    iterable = text[start + iterable.index("[") : balanced(text, start + iterable.index("["))]
                elif name := re.search(r"[A-Z][A-Z0-9_]+", iterable):
                    for other in sources.values():
                        if d := re.search(r"\b(?:const|static)\s+%s\b[^=]*=\s*&?\s*\[" % name.group(0), other):
                            iterable = other[d.end() - 1 : balanced(other, d.end() - 1)]
                            break
                rows = re.findall(r'\(\s*"([A-Za-z][\w.-]*)"', iterable)
                return rows or re.findall(r'"([A-Za-z][\w.-]*)"', iterable)
        return []

    for path, text in sources.items():
        sites = [(m, None) for m in CONSTRUCTOR.finditer(text)]
        sites += [(m, m.group(1)) for m in BUILDER.finditer(text)]
        if helpers:
            sites += [(m, "helper:" + m.group(1)) for m in re.finditer(r"(?<![\w.])(?<!fn )(%s)\s*\(" % "|".join(helpers), text)]
        for m, how in sites:
            open_at = m.end() - 1
            end = balanced(text, open_at)
            body = text[open_at + 1 : end - 1]
            parts = split_args(body)
            if not parts:
                continue
            for identifier in resolve(parts[0], text, m.start()):
                if not re.fullmatch(r"[A-Za-z][\w.-]*", identifier):
                    continue
                facts = found[identifier]
                facts.declared = facts.declared or f"{path}:{text.count(chr(10), 0, m.start()) + 1}"
                kind = re.search(r"ActionKind::(\w+)", body)
                if how and how.startswith("helper:"):
                    helper = helpers[how[7:]]
                    facts.described |= helper.described
                    facts.destructive |= helper.destructive
                    facts.palette &= helper.palette
                    facts.audience = helper.audience or facts.audience
                    facts.kind = facts.kind or (kind.group(1).lower() if kind else helper.kind)
                    attributes(facts, chain(text, end), consts, argument_lists)
                elif how:
                    facts.kind = BUILDERS[how] or (kind.group(1).lower() if kind else facts.kind)
                else:
                    facts.kind = kind.group(1).lower() if kind else facts.kind
                    facts.args |= argument_ids(body, consts, argument_lists)
                    if re.search(r"in_palette\s*:\s*false\s*,\s*\.\.\s*$", text[max(0, m.start() - 120) : m.start()]):
                        facts.palette = False
                    attributes(facts, chain(text, end), consts, argument_lists)
        for m in re.finditer(r"\bfn\s+\w*args\w*\s*\(\s*(\w+)\s*:\s*&(?:'static\s+)?str[^)]*\)[^{;]*ActionArgDef[^{;]*\{", text):
            body = text[m.end() - 1 : balanced(text, m.end() - 1)]
            arms = list(re.finditer(r'((?:(?:"[\w.-]+"|(?:\w+::)*[A-Z][A-Z0-9_]+)\s*\|\s*)*(?:"[\w.-]+"|(?:\w+::)*[A-Z][A-Z0-9_]+))\s*(?:if [^=]*)?=>', body))
            for i, arm in enumerate(arms):
                stop = arms[i + 1].start() if i + 1 < len(arms) else len(body)
                declared = argument_ids(body[arm.end() : stop], consts, argument_lists)
                for token in arm.group(1).split("|"):
                    for identifier in resolve(token, text, m.start()):
                        found[identifier].args |= declared
        for m in MODIFIER.finditer(text):
            end = balanced(text, m.end() - 1)
            parts = split_args(text[m.end() : end - 1])
            if not parts:
                continue
            for identifier in resolve(parts[0], text, m.start()):
                facts = found[identifier]
                what = m.group(1)
                if what == "action_describe":
                    facts.described = True
                elif what == "action_destructive":
                    facts.destructive = True
                elif what == "action_audience":
                    facts.audience = parts[-1].rsplit("::", 1)[-1].lower()
                else:
                    facts.args |= argument_ids(",".join(parts[1:]), consts, argument_lists)
    return found, consts


def read_keys(sources):
    """Argument keys each action's command bridge reads: explicit lookups and the fields of the decoded command struct."""
    structs, variants = {}, collections.defaultdict(set)
    for text in sources.values():
        for m in re.finditer(r"\bstruct\s+(\w+)\s*\{", text):
            body = text[m.end() : balanced(text, m.end() - 1) - 1]
            fields = {}
            for part in split_args(body):
                if f := re.search(r"(?:^|\]|\s)(?:pub(?:\([^)]*\))?\s+)?([a-z_0-9]+)\s*:\s*(.+)$", part, re.S):
                    fields[f.group(1)] = not (f.group(2).strip().startswith("Option<") or "default" in part.split(f.group(1) + ":")[0])
            structs.setdefault(m.group(1), fields)
        for name, kind in re.findall(r"\b([A-Z]\w+)\(\s*(?:[a-z_0-9]+::)*([A-Z]\w+)\s*\)", text):
            variants[name].add(kind)
    keys = collections.defaultdict(set)
    for path, text in sources.items():
        if "command_from_action" not in text and "args-bridge" not in path:
            continue
        arms = list(re.finditer(r'((?:"[A-Za-z][\w.-]*"\s*\|\s*)*"[A-Za-z][\w.-]*")\s*=>', text))
        for i, arm in enumerate(arms):
            stop = arms[i + 1].start() if i + 1 < len(arms) else arm.end() + 600
            body = text[arm.end() : stop]
            body = body.split("\n        _ =>")[0]
            read, taken = set(), []
            for chain_ in CHAIN.finditer(body):
                read.add(tuple(re.findall(r'"(\w+)"', chain_.group(0))))
                taken.append(chain_.span())
            for chain_ in ALIASES.finditer(body):
                read.add(tuple(re.findall(r'"(\w+)"', chain_.group(0))))
                taken.append(chain_.span())
            for many in re.finditer(r'\(\s*&\[((?:\s*"\w+"\s*,?)+)\]\s*\)', body):
                read.add(tuple(re.findall(r'"(\w+)"', many.group(1))))
            for one in re.finditer(r'\b(?:arg|str|string|num|number|bool|f64|u32|text|bounded_text|required|optional|field|str_field|read)\w*\s*\(\s*(?:(?:args|arguments|&args|map|object)\b[^()"]{0,40})?"(\w+)"', body):
                if not any(a <= one.start() < b for a, b in taken) and not re.search(r'"\w+",\s*$', body[: one.start()]):
                    read.add((one.group(1),))
            if "decode(" in body:
                for variant in re.findall(r"Command::(\w+)", body):
                    for struct in variants.get(variant, ()):
                        read |= {(field,) for field, required in structs.get(struct, {}).items() if required}
            for identifier in re.findall(r'"([^"]+)"', arm.group(1)):
                keys[identifier] |= read
    return keys


def normal(key):
    return key.replace("_", "").lower()


def rust_files(root):
    for directory, folders, files in os.walk(root):
        folders[:] = sorted(f for f in folders if not f.startswith(("🧪️", "🧫️")) and f not in ("target", "node_modules", "🗑️generated", "🏭️bridge", "👁️viewer"))
        yield from (os.path.join(directory, f) for f in sorted(files) if f.endswith(".rs"))


def bare(name):
    return re.sub(r"^[^a-zA-Z0-9]+", "", name)


def editors(wanted):
    descriptors = {}
    for path in glob.glob("🌎️hub/🧩️compositions/*/🧩️component/🔣️.json"):
        manifest = json.load(open(path, encoding="utf-8"))["manifest"]
        for app in manifest.get("apps", []):
            if app.get("id", "").endswith("#editor"):
                items = {}
                for item in list(app.get("actions", [])) + [a for w in app.get("windowKinds", []) for a in w.get("actions", [])] + list(app.get("commands", [])) + [c for mode in app.get("modes", []) for c in mode.get("commands", [])] + list(manifest.get("commands", [])):
                    items[item["id"]] = item
                descriptors[tuple(app["id"].split("@")[0].split(".")[1:3])] = items
    for folder in sorted(os.listdir(PLUGINS)):
        plugin = bare(folder)
        artifacts = os.path.join(PLUGINS, folder, "🗿️artifacts")
        if not os.path.isdir(artifacts) or plugin == "tests" or not re.search(wanted, plugin):
            continue
        shared = [p for p in rust_files(os.path.join(PLUGINS, folder)) if "/🗿️artifacts/" not in p]
        for artifact in sorted(os.listdir(artifacts)):
            home = os.path.join(artifacts, artifact)
            own = list(rust_files(home))
            if not any("/✏️editor/" in p for p in own):
                continue
            name = bare(artifact)
            keys = [name, {"2d": plugin + "2d", "3d": plugin + "3d", "5d": plugin + "5d"}.get(name, name), {"2d": "wfc2d", "3d": "wfc3d"}.get(name, name) if plugin == "wfc" else name]
            descriptor = next((descriptors[(plugin, k)] for k in keys if (plugin, k) in descriptors), {})
            yield f"{plugin}/{name}", descriptor, read_sources(own), read_sources(shared)


def audit(label, descriptor, own, shared):
    sources = {**shared, **own}
    found, _ = scan(sources)
    keys = read_keys(own)
    local, _ = scan(own)
    roster = set(descriptor) | set(local) | (set(found) if not descriptor else set())
    rows, agent_total = [], 0
    rules = [(tuple(re.findall(r'"([^"]*)"', m.group(1))), m.group(3).lower()) for text in sources.values() for m in PREFIX_RULE.finditer(text)]
    for identifier in sorted(i for i in roster - FRAMEWORK if not i.startswith("historyEdit")):
        item, facts = descriptor.get(identifier, {}), found.get(identifier) or Facts()
        if identifier not in found and not any(f'"{identifier}"' in text for text in sources.values()) and not identifier.startswith("norm."):
            continue
        semantics = item.get("semantics", {})
        kind = item.get("kind") or facts.kind or "mutation"
        palette = facts.palette and item.get("inPalette", True)
        audience = next((a for prefixes, a in rules if identifier.startswith(prefixes)), None) or facts.audience or semantics.get("audience") or ("input" if kind == "interaction" else "chrome" if kind == "view" and not palette else "agent")
        if audience != "agent":
            continue
        agent_total += 1
        missing = []
        description = semantics.get("description", {}).get("native", {})
        if not (facts.described or (description.get("en") and description.get("de"))):
            missing.append("description")
        destructive = facts.destructive or semantics.get("effects", {}).get("destructive") or semantics.get("policy", {}).get("approval", "never") != "never"
        if not destructive and kind != "view" and identifier not in ADDITIVE and DESTRUCTIVE.search(identifier) and not GESTURE.search(identifier):
            missing.append("approval?")
        declared = {normal(a["id"]) for a in item.get("args", [])} | {normal(a) for a in facts.args}
        unread = sorted("|".join(group) for group in keys.get(identifier, ()) if group and not (declared | HOST_KEYS) & {normal(k) for k in group})
        if unread:
            missing.append("args?" + ",".join(unread))
        if missing:
            rows.append((identifier, kind, missing, facts.declared or "descriptor only"))
    return {"editor": label, "agentActions": agent_total, "descriptor": bool(descriptor), "findings": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--plugins", default=".")
    parser.add_argument("--editor", default=".")
    parser.add_argument("--summary", action="store_true")
    parser.add_argument("--json", action="store_true")
    options = parser.parse_args()
    results = [audit(*e) for e in editors(options.plugins) if re.search(options.editor, e[0])]
    if options.json:
        print(json.dumps(results, ensure_ascii=False, indent=1))
        return
    for r in results:
        count = collections.Counter(m.split("?")[0] for row in r["findings"] for m in row[2])
        print(f"== {r['editor']}: agent {r['agentActions']}, findings {len(r['findings'])} {dict(count)}{'' if r['descriptor'] else ' (no descriptor)'}")
        if not options.summary:
            for identifier, kind, missing, at in r["findings"]:
                print(f"   {identifier} [{kind}] {' '.join(missing)}  {at.replace(PLUGINS + '/', '')}")


main()
