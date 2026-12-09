"""Adds the missing TypeScript test leaf of every example unit listed as `semio-examples-test-ts-<unit>` by the preview (idempotent)."""
import json, os, sys
root, preview = sys.argv[1], sys.argv[2]
for row in json.load(open(preview, encoding="utf8")):
    if not row[0].startswith("semio-examples-test-ts-"):
        continue
    unit = row[0][len("semio-examples-test-ts-"):]
    tests = os.path.join(root, unit, "🧪️tests")
    kinds = [d for d in sorted(os.listdir(tests)) if os.path.isdir(os.path.join(tests, d)) and os.path.exists(os.path.join(tests, d, "🦀️.rs"))]
    target = os.path.join(tests, kinds[0]) if kinds else tests
    leaf = os.path.join(target, "🟦️.ts")
    if os.path.exists(leaf):
        continue
    slug = os.path.basename(unit)
    id_ = slug[slug.index("️") + 1:]
    up = "../" * (len(os.path.relpath(target, os.path.join(root, unit)).split(os.sep)))
    ts = os.path.join(root, unit, "🟦️.ts")
    imports_id = os.path.exists(ts) and "export const ID" in open(ts, encoding="utf8").read()
    lines = [f"/** 🔬️ Example `{id_}`: the leaf names its slug and every asset ships real content. */", 'import { expect, test } from "bun:test";', 'import { readdirSync, statSync } from "node:fs";', 'import { dirname, join } from "node:path";', 'import { fileURLToPath } from "node:url";']
    if imports_id:
        lines.append(f'import {{ ID }} from "{up}🟦️.ts";')
    lines += ["", f'const assets = join(dirname(fileURLToPath(import.meta.url)), "{up}🖼️assets");', "const files = (dir: string): string[] => readdirSync(dir, { withFileTypes: true }).flatMap((entry) => (entry.isDirectory() ? files(join(dir, entry.name)) : [join(dir, entry.name)]));", ""]
    if imports_id:
        lines += [f'test("the leaf id is the slug", () => expect(ID).toBe("{id_}"));', ""]
    lines += ['test("every asset ships real content", () => {', "  const found = files(assets);", "  expect(found.length).toBeGreaterThan(0);", "  for (const file of found) expect(statSync(file).size, file).toBeGreaterThan(0);", "});", ""]
    open(leaf, "w", encoding="utf8").write("\n".join(lines))
    print("wrote", os.path.relpath(leaf, root))
