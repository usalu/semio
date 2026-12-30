"""🥾️ Reads the joins a PDF editor checks only when it boots, on the stacked trees of both rounds: live (known to boot), round 1 (live + wave 4), round 2 (+ the note session's set + wave5.patch + wave5-raw.patch).
check-boot-joins.py [--set <note set>]           builds the trees in a temporary folder and checks them
check-boot-joins.py --tree NAME=<folder> …       checks folders that hold the PDF plugin (and the stdio registry contract) under their repository paths
Exit code 1 when a tree has a finding. It reads source text: it cannot prove the joins the compiler builds, only that the declarations they are built from agree."""
import contextlib, io, json, os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__)); T = os.path.dirname(os.path.dirname(HERE)); ROOT = os.path.abspath(os.path.join(T, *[".."] * 7))
PDF = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf"; BASE = PDF + "/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base"; EDITOR = BASE + "/✏️editor"
CONTRACT = "✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/✏️editing"
PROTOTYPE = "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️pdf17-editor-prototype/🦀️.rs"
NOTE_SET = "/private/tmp/claude-501/s/656587199753/scratchpad/round2/set"
NOTE_EDITOR = "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor"
NOTE_ROWS = "/private/tmp/claude-501/s/656587199753/scratchpad/note-proof-rows"
EDITORS = {"Pdf17Editor (the prototype component)": EDITOR + "/🦀️.rs", "PDF 1.7 subset kit (not in the prototype)": EDITOR + "/🧰️kit/🧾️pdf17/🦀️.rs", "PDF 1.4 subset kit (not in the prototype)": EDITOR + "/🧰️kit/🧾️pdf14/🦀️.rs"}

def names(patch):
    hits = (re.match(r"^(?:---|\+\+\+) (?:[ab]/)?(.+?)(?:\t.*)?$", l) for l in open(patch, encoding="utf8", errors="replace").read().split("\n"))
    return {m.group(1).strip('"') for m in hits if m and m.group(1) != "/dev/null" and "/" in m.group(1)}

def apply(tree, patch, *flags):
    return subprocess.run(["patch", "-p1", "-F0", "--batch", "--no-backup-if-mismatch", *flags, "-d", tree], stdin=open(patch, "rb"), capture_output=True, text=True, errors="replace")

def build(folder, note_set):
    wave4 = os.path.join(T, "WAVE-4", "integrated", "wave4.patch"); five = [os.path.join(HERE, n) for n in ("wave5.patch", "wave5-raw.patch", "pdf-displaced-states.patch")]
    live = os.path.join(folder, "live"); skip = shutil.ignore_patterns("target", "node_modules", "dist", "📤️dist", "rustc-ice*")
    for n in (PDF, CONTRACT, NOTE_EDITOR): shutil.copytree(os.path.join(ROOT, n), os.path.join(live, n), symlinks=True, ignore=skip)
    extra = {n for p in [wave4, *five] for n in names(p) if not n.startswith(PDF + "/")} | {PROTOTYPE}
    for n in extra:
        if os.path.isfile(os.path.join(ROOT, n)): os.makedirs(os.path.dirname(os.path.join(live, n)), exist_ok=True); shutil.copy2(os.path.join(ROOT, n), os.path.join(live, n))
    landed = subprocess.run([sys.executable, os.path.join(HERE, "wave4-landed.py"), live]).returncode == 0
    one = os.path.join(folder, "round1"); shutil.copytree(live, one, symlinks=True)
    if not landed:
        r = apply(one, wave4, "--forward")
        if r.returncode: sys.exit("wave4.patch does not apply:\n" + r.stdout[-1500:])
    two = os.path.join(folder, "round2"); shutil.copytree(one, two, symlinks=True)
    if os.path.isdir(note_set):
        for d, _, fs in os.walk(note_set):
            for f in fs:
                n = os.path.relpath(os.path.join(d, f), note_set)
                if n.split(os.sep)[0] == "base" or n in ("apply.py", "README.md") or not (n.startswith(PDF + "/") or n.startswith(CONTRACT + "/")): continue
                os.makedirs(os.path.dirname(os.path.join(two, n)), exist_ok=True); shutil.copyfile(os.path.join(d, f), os.path.join(two, n))
    else:
        print("note: the note session's set is not readable; its PDF files are not in round 2")
    for d, _, fs in os.walk(NOTE_ROWS):
        for f in fs:
            n = os.path.relpath(os.path.join(d, f), NOTE_ROWS)
            if n.startswith(NOTE_EDITOR + "/"): os.makedirs(os.path.dirname(os.path.join(two, n)), exist_ok=True); shutil.copyfile(os.path.join(d, f), os.path.join(two, n))
    for p in five:
        r = apply(two, p, "--forward")
        if r.returncode: sys.exit(os.path.basename(p) + " does not apply:\n" + "\n".join(l for l in r.stdout.splitlines() if "patching" not in l)[-1500:])
    return {"live": live, "round1": one, "round2": two}

class Tree:
    def __init__(self, folder):
        self.folder = folder; self.texts = {}
        for d, _, fs in os.walk(os.path.join(folder, PDF)):
            if "🧪️tests" in d: continue
            for f in fs:
                if f.endswith((".rs", ".json", ".proto")) and not os.path.islink(os.path.join(d, f)): self.texts[os.path.relpath(os.path.join(d, f), folder)] = None

    def text(self, name):
        if self.texts.get(name) is None:
            path = os.path.join(self.folder, name)
            self.texts[name] = open(path, encoding="utf8", errors="replace").read() if os.path.isfile(path) else ""
        return self.texts[name]

    def rust(self):
        return (n for n in list(self.texts) if n.endswith(".rs"))

def line(text, position): return text.count("\n", 0, position) + 1
def strings(body): return re.findall(r'"((?:[^"\\]|\\.)*)"', body)

def array(text, pattern):
    """The bracketed body that follows `pattern` and where it starts."""
    m = re.search(pattern, text)
    if not m: return None, 0
    start = text.index("[", m.end() - 1); depth = 0; quoted = False; i = start
    while i < len(text):
        c = text[i]
        if quoted:
            if c == "\\": i += 1
            elif c == '"': quoted = False
        elif c == '"': quoted = True
        elif c == "[": depth += 1
        elif c == "]":
            depth -= 1
            if not depth: return text[start + 1:i], start
        i += 1
    return None, 0

def items(body):
    depth = 0; count = 0; current = False; quoted = False; i = 0
    while i < len(body):
        c = body[i]
        if quoted:
            if c == "\\": i += 1
            elif c == '"': quoted = False
        elif c == '"': quoted = True; current = True
        elif c in "([{<" and not (c == "<" and body[i - 1:i] in (" ", "=", "<")): depth += 1; current = True
        elif c in ")]}>" and not (c == ">" and body[i - 1:i] in ("-", "=", " ", ">")): depth -= 1
        elif c == "," and depth <= 0:
            count += current; current = False
        elif not c.isspace(): current = True
        i += 1
    return count + current

DECLARE = r'(?:\b(?:action|edit_action|edit_command|command|command_definition|view_action|hidden_command)\w*\(\s*|ActionDefinition::new\w*\(\s*|CommandDefinition::new\w*\(\s*|DialogDefinition::new\(\s*)"([A-Za-z][\w-]*)"'

def declared_ids(tree):
    found = {}
    for n in tree.rust():
        if "/✏️editor/" not in n and "/👁️viewer/" not in n: continue
        s = tree.text(n)
        for m in re.finditer(DECLARE, s): found.setdefault(m.group(1), f"{n}:{line(s, m.start())}")
        for m in re.finditer(r"const \w*(?:ACTION|COMMAND)_IDS\s*:[^=]*=\s*&?", s):
            body, at = array(s[m.start():], r"=\s*&?")
            for i in strings(body or ""): found.setdefault(i, f"{n}:{line(s, m.start())}")
            for constant in re.findall(r"\b([A-Z][A-Z0-9_]+)\b", body or ""):
                for n2 in tree.rust():
                    hit = re.search(r"const " + constant + r'\s*:\s*&(?:\'static )?str\s*=\s*"([\w-]+)"', tree.text(n2))
                    if hit: found.setdefault(hit.group(1), f"{n}:{line(s, m.start())}"); break
    return found

def editor(tree, name, path, findings, declared):
    s = tree.text(path)
    if not s: return None
    at = s.find("bounded_native_editing_editor! {")
    if at < 0: return None
    block = s[at:s.find("\n}\n", at)]
    lists = {}
    for key in ("tools", "host_tools", "transient_tools"):
        m = re.search(r"\n\s+" + key + r": \[", block)
        if m:
            body, start = array(block[m.start():], r": ")
            lists[key] = (strings(body), line(s, at + m.start()) + 1)
    roster_at = s.find("snapshot_editing_command_roster!(")
    body, _ = array(s[roster_at:], r",\s*") if roster_at >= 0 else (None, 0)
    roster = strings(body or ""); roster_line = line(s, roster_at)
    native = []
    support = re.search(r"native:\s*\{[^}]*?tools: \[([^\]]*)\]", s, re.S)
    if support: native = strings(support.group(1))
    where = lambda key: f"{path}:{lists[key][1]}" if key in lists else path
    every = [(i, key) for key, (ids, _) in lists.items() for i in ids] + [(i, "native factory") for i in native]
    seen = {}
    for i, key in every:
        if i in seen: findings.append(f"{where(key if key in lists else 'tools')}: tool '{i}' is listed in {seen[i]} and again in {key}")
        seen[i] = key
    for i in sorted({x for x in roster if roster.count(x) > 1}): findings.append(f"{path}:{roster_line}: command roster names '{i}' {roster.count(i)} times")
    for i in sorted(set(roster) - set(seen)): findings.append(f"{path}:{roster_line}: roster id '{i}' has no factory, so no proof row joins it")
    for i in sorted(set(seen) - set(roster)): findings.append(f"{where(seen[i] if seen[i] in lists else 'tools')}: tool '{i}' ({seen[i]}) is not in the command roster, so its proof row is unexpected")
    if declared is not None:
        for i in sorted(set(seen)):
            if i not in declared: findings.append(f"{where(seen[i] if seen[i] in lists else 'tools')}: tool '{i}' has no action or command declaration, so its proof row is rejected at boot")
    contracts = sorted(set(re.findall(r"\n\s+contract: ([^\n]+?),?(?=\n|$)", block)))
    return {"lists": {k: v[0] for k, v in lists.items()}, "native": native, "roster": roster, "contracts": contracts}

def contract_join(tree, findings):
    """Proof rows and factories must be built from the same contract expression."""
    def read(name):
        p = os.path.join(tree.folder, name); return open(p, encoding="utf8").read() if os.path.isfile(p) else ""
    factories = read(CONTRACT + "/🛠️tool-job-factories/🦀️.rs"); table = {}
    if factories:
        bounded = factories.split("fn bounded_native_edit_bounded_first_step_proofs", 1)[-1][:700]
        proof = re.search(r"tool_id, artifact_schema, ([^)]*\(\))", bounded); factory = re.search(r"fn execution_contract\(&self\) -> ToolExecutionContract \{\s*([^}]*?)\s*\}", factories)
        table["bounded native tools"] = (proof and proof.group(1).replace("E::", ""), factory and factory.group(1).replace("E::", ""))
        snapshot = factories.split("fn snapshot_edit_bounded_first_step_proofs", 1)[-1][:700]
        second = re.findall(r"fn execution_contract\(&self\) -> ToolExecutionContract \{\s*([^}]*?)\s*\}", factories)
        table["snapshot edit tools"] = ("snapshot_edit_execution_contract()" if "snapshot_edit_execution_contract()" in snapshot else None, second[1] if len(second) > 1 else None)
        for label, (a, b) in table.items():
            if not a or not b or a != b: findings.append(f"{CONTRACT}/🛠️tool-job-factories/🦀️.rs: {label}: proof rows use {a!r}, the factory {b!r}")
    admission = next((n for n in tree.rust() if n.endswith("🖼️image-authoring/📥️admission.rs")), None); editor_text = tree.text(EDITOR + "/🦀️.rs")
    if admission:
        s = tree.text(admission); m = re.search(r"fn execution_contract\(&self\)[^{]*\{\s*([^}]*?)\s*\}", s); p = re.search(r"native:\s*\{[^}]*?contract: ([^,\n]+)", editor_text, re.S)
        if not (m and p and m.group(1).split("::")[-1] == p.group(1).strip().split("::")[-1]):
            findings.append(f"{admission}:{line(s, m.start()) if m else 1}: import-local-image factory contract {m and m.group(1)!r} differs from its proof row {p and p.group(1)!r}")
    values = {}
    for n in tree.rust():
        if "/✏️editor/" not in n: continue
        s = tree.text(n)
        for m in re.finditer(r"ToolExecutionContract::(\w+)\(([^;{}]*?)\)\s*[,;\n}]", s): values.setdefault(n.split("🧱️base/")[-1], []).append(f"{m.group(1)}({' '.join(m.group(2).split())})")
    return values

def complete_tables(tree, findings):
    """Fixed tables the compiler cannot prove complete."""
    for n in tree.rust():
        s = tree.text(n)
        for m in re.finditer(r"const (\w+)\s*:\s*\[[^\[\]=]*(?:\[[^\]]*\])?[^\[\]=;]*;\s*(\d+)\]\s*=\s*\[", s):
            body, _ = array(s[m.start():], r"=\s*")
            if body is not None and ";" not in body[:40] and items(body) != int(m.group(2)):
                findings.append(f"{n}:{line(s, m.start())}: {m.group(1)} declares {m.group(2)} entries and holds {items(body)}")
        for m in re.finditer(r"pub enum (PdfFault|SaveCause)\s*\{(.*?)\n\}", s, re.S):
            variants = re.findall(r"^\s+([A-Z]\w*)\b", re.sub(r"//[^\n]*", "", m.group(2)), re.M)
            body, at = array(s, r"const ALL\s*:[^=]*=\s*") if m.group(1) == "PdfFault" else (None, 0)
            if body is not None:
                listed = re.findall(r"PdfFault::(\w+)", body)
                for v in variants:
                    if v not in listed: findings.append(f"{n}:{line(s, at)}: PdfFault::{v} is missing from ALL, so it has no notice")
                for v in sorted({x for x in listed if listed.count(x) > 1}): findings.append(f"{n}:{line(s, at)}: PdfFault::{v} is in ALL twice")
        codes = re.findall(r'PdfFault::\w+ => "(stdio\.pdf\.[\w.-]+)"', s)
        for c in sorted({x for x in codes if codes.count(x) > 1}): findings.append(f"{n}:{line(s, s.index(c))}: notice code '{c}' belongs to two faults")

def mutations(tree, findings):
    path = BASE + "/🧬️schema/🧬️mutations/🦀️.rs"; s = tree.text(path); m = re.search(r"pub enum PdfMutation \{(.*?)\n\}", s, re.S)
    variants = re.findall(r"^\s+([A-Z]\w*)\(", m.group(1), re.M) if m else []
    text_path = BASE + "/🚪️io/📝️text/🧬️mutations/🦀️.rs"; text = tree.text(text_path); body, at = array(text, r"TEXT_OPCODE_REGISTRY\s*:[^=]*=\s*&?")
    registry = re.findall(r'\("(\w+)",', body or "")
    for v in variants:
        if registry and v not in registry: findings.append(f"{text_path}:{line(text, at)}: mutation {v} is missing from TEXT_OPCODE_REGISTRY")
    for v in sorted({x for x in registry if registry.count(x) > 1}): findings.append(f"{text_path}:{line(text, at)}: {v} is registered twice")
    opcodes = {}; identifiers = {}
    for n in tree.rust():
        if "🧬️mutations" not in n or "/7️⃣1.7/🪆️subsets/🧱️base/" not in n: continue
        s2 = tree.text(n)
        for o in re.finditer(r'const TEXT_OPCODE\s*:\s*&(?:\'static )?str\s*=\s*"([^"]+)"', s2): opcodes.setdefault(o.group(1), []).append(f"{n}:{line(s2, o.start())}")
    for code, places in opcodes.items():
        if len(places) > 1: findings.append(f"{places[1]}: text opcode '{code}' is also used at {places[0]}")
    proto_path = BASE + "/🧬️schema/🧬️mutations/🛰️.proto"; proto = tree.text(proto_path); oneof = re.search(r"oneof mutation \{(.*?)\n\s*\}", proto, re.S); fields = []
    if oneof:
        fields = re.findall(r"=\s*(\d+);", oneof.group(1))
        for f in sorted({x for x in fields if fields.count(x) > 1}): findings.append(f"{proto_path}:{line(proto, oneof.start())}: proto field number {f} is used {fields.count(f)} times")
    for n in list(tree.texts):
        if n.endswith(".json") and "🧬️schema" in n:
            raw = tree.text(n)
            try: document = json.loads(raw)
            except ValueError: findings.append(f"{n}:1: not JSON"); continue
            if isinstance(document, dict) and isinstance(document.get("$id"), str): identifiers.setdefault(document["$id"], []).append((n, json.dumps(document, sort_keys=True)))
    for i, places in identifiers.items():
        if len({p[1] for p in places}) > 1: findings.append(f"{places[1][0]}:1: schema $id '{i}' is also declared, with other content, at {places[0][0]}")
    return {"variants": len(variants), "registered": len(registry), "proto fields": len(fields)}

def note_joins(tree, findings):
    """The note editor's retained tools: one proof row, one publication contract and one command arm each, and every row takes the retained contract itself (the note session's own reading, restated)."""
    def read(name):
        p = os.path.join(tree.folder, NOTE_EDITOR, name); return open(p, encoding="utf8").read() if os.path.isfile(p) else ""
    editor, retained, bridge = read("🦀️.rs"), read("🧵️retained/🦀️.rs"), read("🎼️command-enum/🦀️.rs")
    if not editor: return None
    declared = re.search(r"NOTE_RETAINED_TOOL_IDS: &\[&str\] = &\[(.*?)\];", retained, re.S); ids = strings(declared.group(1)) if declared else []
    listed = re.search(r"contract: crate::editor::note::retained::note_contract\(\),\s*tools: \[(.*?)\]", editor, re.S)
    if listed: rows = strings(listed.group(1))
    else:
        rows = []
        for m in re.finditer(r'"(\w+)" => semio_framework::ToolExecutionContract::(\w+)\(([^)]*)\)', editor):
            rows.append(m.group(1)); spelled = f"{m.group(2)}({m.group(3)})"
            own = re.search(r"fn note_contract\(\) -> ToolExecutionContract \{\s*(?:semio_framework::)?ToolExecutionContract::(\w+)\(([^)]*)\)", retained)
            def valued(arguments):
                constants = dict(re.findall(r"const ([A-Z_]+): usize = ([\d_]+);", retained))
                return [constants.get(x.strip(), x.strip()).replace("_", "") for x in arguments.split(",")]
            if own and (m.group(2), valued(m.group(3))) != (own.group(1), valued(own.group(2))): findings.append(f"{NOTE_EDITOR}/🦀️.rs:{line(editor, m.start())}: note tool '{m.group(1)}' proof row spells {spelled}, its factory {own.group(1)}({own.group(2)})")
    for label, found in (("proof rows", rows), ("publication contracts", re.findall(r'ArtifactToolPublicationContract \{ tool_id: "(\w+)"', retained))):
        if sorted(found) != sorted(ids): findings.append(f"{NOTE_EDITOR}/🦀️.rs: note {label}: missing {sorted(set(ids) - set(found))}, extra {sorted(set(found) - set(ids))}")
    for i in ids:
        if f'"{i}"' not in bridge: findings.append(f"{NOTE_EDITOR}/🎼️command-enum/🦀️.rs: note tool '{i}' has no command arm")
    return f"{len(ids)} retained tools, rows {'take note_contract()' if listed else 'spell their own numbers'}"

def keyed(finding): return re.sub(r":\d+:", ":", finding)

def check(label, folder, baseline=None):
    tree = Tree(folder); findings = []; declared = declared_ids(tree)
    editors = {name: editor(tree, name, path, findings, declared) for name, path in EDITORS.items()}
    values = contract_join(tree, findings); complete_tables(tree, findings); counts = mutations(tree, findings); note = note_joins(tree, findings)
    prototype = os.path.join(folder, PROTOTYPE); mounted = re.findall(r"(\w+Editor)>>", open(prototype, encoding="utf8").read()) if os.path.isfile(prototype) else None
    known = [f for f in findings if baseline is not None and keyed(f) in baseline and NOTE_EDITOR not in f]
    findings = [f for f in findings if f not in known]
    if label == "live": print("== live boots; what the reading finds there is a limit of the reading, listed once and not counted again:")
    print(f"== {label}: {len(findings)} {'unresolved by reading' if label == 'live' else 'new findings'}{'' if baseline is None else f' ({len(known)} as in live)'}; mutations {counts}; prototype mounts {mounted if mounted is not None else 'not in this tree'}")
    if note: print(f"   note editor: {note}")
    for name, e in editors.items():
        if e: print(f"   {name}: " + ", ".join(f"{k} {len(v)}" for k, v in e["lists"].items()) + f", native factory {len(e['native'])}, roster {len(e['roster'])}, contract {e['contracts'] or 'default'}")
    for f in findings: print("   FINDING", f)
    return findings, editors, values

def prove(folder, trees):
    """Breaks copies of round 2 on purpose and demands that each break is found."""
    baseline = {keyed(f) for f in check("live", trees["live"])[0]}
    breaks = [
        ("a changed number in a factory contract", "🖼️image-authoring/📥️admission.rs", "fn execution_contract(&self) -> semio_plugin::ToolExecutionContract { $crate::CONTRACT }", "fn execution_contract(&self) -> semio_plugin::ToolExecutionContract { semio_plugin::ToolExecutionContract::resumable(1, 4096, 16384, 1, 7500, 1, 1) }", "import-local-image factory contract"),
        ("a changed number in the bounded factory", CONTRACT + "/🛠️tool-job-factories/🦀️.rs", "        E::native_edit_execution_contract()", "        ToolExecutionContract::bounded_first_step(1, 4_096, 4_096, 1, 7_500)", "bounded native tools: proof rows use"),
        ("a tool listed twice", EDITOR + "/🦀️.rs", '    host_tools: ["insert-image", ', '    host_tools: ["set-page", "insert-image", ', "listed in tools and again in host_tools"),
        ("a tool without a declaration", EDITOR + "/🦀️.rs", '    host_tools: ["insert-image", ', '    host_tools: ["nobody-declares-this", "insert-image", ', "has no action or command declaration"),
        ("a note proof row spelling its own numbers", NOTE_EDITOR + "/🦀️.rs", "contract: crate::editor::note::retained::note_contract(),", 'contract: semio_framework::ToolExecutionContract::resumable(1, 1, 1, 1, 1, 1, 1),', "note proof rows: missing"),
        ("a fixed table one entry short", BASE + "/🚪️io/📝️text/🧬️mutations/🦀️.rs", '    ("RemovePage", remove_page::TEXT_OPCODE),\n', "", "missing from TEXT_OPCODE_REGISTRY"),
    ]
    passed = True
    for label, where, before, after, expected in breaks:
        mutant = os.path.join(folder, "mutant"); shutil.rmtree(mutant, ignore_errors=True); shutil.copytree(trees["round2"], mutant, symlinks=True)
        name = next((n for n in Tree(mutant).rust() if n.endswith(where)), where); path = os.path.join(mutant, name); text = open(path, encoding="utf8").read()
        if before not in text: print("self-test cannot place", label); passed = False; continue
        open(path, "w", encoding="utf8").write(text.replace(before, after, 1))
        quiet = io.StringIO()
        with contextlib.redirect_stdout(quiet): found = check("mutant", mutant, baseline)[0]
        hit = [f for f in found if expected in f]; passed &= bool(hit)
        print("self-test", "caught  " if hit else "MISSED  ", label, "->", hit[0].split("🧱️base/")[-1][:200] if hit else found[:2])
    return passed

def main():
    arguments = sys.argv[1:]; note_set = NOTE_SET; trees = {}; self_test = False
    while arguments:
        flag = arguments.pop(0)
        if flag == "--set": note_set = arguments.pop(0)
        elif flag == "--self-test": self_test = True
        elif flag == "--tree": name, folder = arguments.pop(0).split("=", 1); trees[name] = folder
        else: sys.exit(__doc__)
    with tempfile.TemporaryDirectory() as folder:
        trees = trees or build(folder, note_set)
        if self_test: sys.exit(0 if prove(folder, trees) else 1)
        baseline = None; results = {}
        for label, path in trees.items():
            findings, editors, values = check(label, path, baseline)
            if baseline is None and label == "live": baseline = {keyed(f) for f in findings}
            results[label] = (findings, editors, values)
        labels = list(results)
        for before, after in zip(labels, labels[1:]):
            print(f"-- {before} -> {after}")
            for name in EDITORS:
                a, b = results[before][1][name], results[after][1][name]
                if not a or not b: continue
                for key in sorted(set(a["lists"]) | set(b["lists"])):
                    new = sorted(set(b["lists"].get(key, [])) - set(a["lists"].get(key, []))); gone = sorted(set(a["lists"].get(key, [])) - set(b["lists"].get(key, [])))
                    if new or gone: print(f"   {name}: {key} +{new} -{gone}")
                if a["contracts"] != b["contracts"]: print(f"   {name}: contract changed {a['contracts']} -> {b['contracts']}")
            for n in sorted(set(results[before][2]) | set(results[after][2])):
                if results[before][2].get(n) != results[after][2].get(n): print(f"   work budgets in {n}: {results[before][2].get(n)} -> {results[after][2].get(n)}")
        sys.exit(1 if any(r[0] for label, r in results.items() if label != "live") else 0)

main()
