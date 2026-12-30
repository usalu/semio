"""🚪️ Turn 20: the Next.js facade loses `/api/v1/diff`, `/api/v1/repo` and `/api/v1/scope`, and the schema loses the definitions nothing else reads. After `coordinator.py`; then delete `facade-delete.txt`.

Usage / Aufruf: python3 -B facade.py [--check | --apply | --overlay DIR]"""
import json
import re

from patch import MODULES, Patch

patch = Patch()
C = MODULES + "🖥️server/🎛️coordinator/"
LIBRARY = MODULES + "📚️library/"
GONE = ("FileSnapshot", "DiffIngestRequest", "DiffIngestResponse", "IndexFileRequest", "ReindexRequest", "ReindexResponse", "ScopeListResponse")
REMOVED = ("🧾️diff", "📚️repository", "🎯️scope")
ROUTES = ("diff", "repo", "scope")


def drop(name, pattern):
    """✂️ Cuts every match, at least one, and keeps the file's JSON valid."""
    text, hits = re.subn(pattern, "", patch.read(name), flags=re.S | re.M)
    if not hits:
        raise SystemExit(f"{name}: nothing matches {pattern!r}")
    if name.endswith(".json") and "tsconfig" not in name:
        text = re.sub(r",(\s*[\]}])", r"\1", text)
        json.loads(text)
    patch.changed[name] = text


schema = C + "🧬️schema/🔣️.json"
parsers = C + "🧬️schema/🟦️.ts"
cases = C + "🧪️tests/🧫️fixtures/📨️rest-cases.json"
for export in GONE:
    camel = export[0].lower() + export[1:]
    drop(schema, rf'^    "{export}": (?:\{{[^\n]*\}},?\n|\{{\n.*?^    \}},?\n)')
    if export != "ScopeListResponse":
        drop(parsers, rf"(?:^/\*\*[^\n]*\n)?^export interface {export} \{{.*?^\}}\n\n")
        drop(parsers, rf"(?:^/\*\*[^\n]*\n)?^const {camel} = record<{export}>\((?:[^\n]*\);\n|\{{\n.*?^\}}\);\n)\n?")
    else:
        drop(parsers, rf"(?:^/\*\*[^\n]*\n)?^export type {export} = [^\n]*\n\n?")
    drop(parsers, rf"^export const parse{export} = [^\n]*\n")
    drop(parsers, rf"^  {export}: parse{export},\n")
    if f'"export": "{export}"' in patch.read(cases):
        drop(cases, rf'^    \{{ "export": "{export}",[^\n]*\n|^    \{{\n      "export": "{export}",.*?^    \}},?\n')

for folder in REMOVED:
    for config, form in ((MODULES + "🖥️server/tsconfig.next.json", r'^ +"🎛️coordinator/{}/\*\*/\*\.tsx?",?\n'), (MODULES + "🖥️server/tsconfig.json", r'^ +"🎛️coordinator/{}/\*\*",?\n')):
        drop(config, form.format(folder))
    drop(LIBRARY + "🏗️build/🔬️typecheck/🔣️.json", rf'^ +"{C}{folder}",?\n')

purity = LIBRARY + "🧪️tests/🧫️fixtures/🧼️remaining-package-purity-authority/🔣️.json"
ownership = LIBRARY + "🧪️tests/🧫️fixtures/🦑️repo-source-ownership/🔣️.json"
closure = LIBRARY + "🧪️tests/🧫️fixtures/🧱️manifestless-source-closure/🔣️.json"
for route in ROUTES:
    source = f"{C}📦️packages/🟦️typescript/app/api/v1/{route}/route.ts"
    drop(purity, rf'^    \[\n      "{source}",.*?^    \],?\n')
    drop(ownership, rf'^    \{{\n      "legacy": "{source}",.*?^    \}},?\n')
for folder in REMOVED:
    if f'"consumer": "{C}{folder}/' in patch.read(closure):
        drop(closure, rf'^    \{{\n(?:      "(?!consumer)[^\n]*\n)*      "consumer": "{C}{folder}/[^\n]*\n    \}},?\n')
patch.finish()
