#!/usr/bin/env python3
"""📇️ A full build's catalog never drops a plugin silently: `generate --complete` refuses, naming each plugin the render leaves out and why; plain `generate` keeps withholding for development and keeps printing them.
apply.py [--check] [--root <tree>]; usable more than once."""
import json, pathlib, sys
check = '--check' in sys.argv
root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1] if '--root' in sys.argv else '/Users/ueli/Documents/semio/.cache/native-mcp/live-next')
REGISTRY = root / '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry'
P = REGISTRY / '📽️projection/🟦️.ts'
texts = {P: P.read_text(encoding='utf8')}
def sub(old, new):
    if new in texts[P]: return
    assert texts[P].count(old) == 1, (old[:90], texts[P].count(old))
    texts[P] = texts[P].replace(old, new)
sub('''    const { files, entries, diagnostics, playgrounds, frameworkPackages } = renderCatalogFiles(repoRoot, recording.view, "exclude", this.publication);
''', '''    const { files, entries, diagnostics, playgrounds, frameworkPackages } = renderCatalogFiles(repoRoot, recording.view, "exclude", this.publication);
    if (_segments.includes("--complete")) requireCompleteCatalogV1(diagnostics);
''')
if 'export function requireCompleteCatalogV1' not in texts[P]:
    at = texts[P].index('export class GenerateScript extends BundleScript {')
    at = texts[P].rfind('\n\n', 0, at) + 2
    texts[P] = texts[P][:at] + '''/** 📇️ Refuses the catalog of a full build that would leave a plugin out, naming every one with its reason. */
export function requireCompleteCatalogV1(diagnostics: readonly Readonly<Record<string, unknown>>[]): void {
  if (diagnostics.length === 0) return;
  const reason = (row: Readonly<Record<string, unknown>>): string => [row.code, row.descriptorChannel === undefined ? "" : `(descriptor app channel ${JSON.stringify(row.descriptorChannel)}, host ${row.hostChannel})`, row.dependency === undefined ? "" : `(needs ${row.dependency})`, row.detail ?? ""].filter(Boolean).join(" ");
  throw new Error(`incomplete plugin catalog, ${diagnostics.length} plugin(s) left out:\\n${diagnostics.map((row) => `  - ${row.pluginId}: ${reason(row)}`).join("\\n")}`);
}

''' + texts[P][at:]
CASES = [
    {"name": "nothing left out", "diagnostics": [], "refused": []},
    {"name": "a stale descriptor", "diagnostics": [{"code": "stale-channel", "pluginId": "animate", "descriptorChannel": 25, "hostChannel": 27}], "refused": ["animate: stale-channel (descriptor app channel 25, host 27)"]},
    {"name": "a stale dependency", "diagnostics": [{"code": "stale-channel", "pluginId": "note", "descriptorChannel": 25, "hostChannel": 27}, {"code": "stale-channel-dependency", "pluginId": "space", "dependency": "note"}], "refused": ["note: stale-channel", "space: stale-channel-dependency (needs note)"]},
]
LAW = REGISTRY / '🧪️tests/📇️complete-catalog'
texts[LAW / '🔣️.json'] = '[\n' + ',\n'.join('  ' + json.dumps(case) for case in CASES) + '\n]\n'
texts[LAW / '🟦️.ts'] = '''/** 📇️ LAW: a full build's catalog is refused with every plugin it would leave out and why; it is accepted only with none. */
import { describe, expect, test } from "vitest";
import cases from "./🔣️.json" with { type: "json" };
import { requireCompleteCatalogV1 } from "../../📽️projection/🟦️.ts";

describe("complete catalog", () => {
  for (const row of cases) {
    test(row.name, () => {
      let message = "";
      try { requireCompleteCatalogV1(row.diagnostics); } catch (error) { message = (error as Error).message; }
      expect(message === "").toBe(row.refused.length === 0);
      for (const line of row.refused) expect(message).toContain(line);
    });
  }
});
'''
for path, text in texts.items():
    if not path.exists() or path.read_text(encoding='utf8') != text:
        print('would write' if check else 'wrote', path.relative_to(root))
        if not check:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding='utf8')
