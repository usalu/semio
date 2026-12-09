import os
root = "✏️s/🔌️plugins/📕️norm/🗿️artifacts"
rows = [("en1990","high-consequence-office"),("en1992","liquid-retaining-fem-anchor"),("en1993","high-strength-connection"),("en1994","composite-bridge-girder"),("en1996","loadbearing-wall"),("en1995","glulam-footbridge"),("en1999","aluminium-roof-purlin"),("en1998","seismic-rc-frame")]
def find(parent, suffix):
    hits = [n for n in os.listdir(parent) if n.endswith(suffix)]
    assert len(hits) == 1, (parent, suffix, hits)
    return hits[0]
for k, ex in rows:
    art = find(root, k)
    any_dir = f"{root}/{art}/🏅️standards/🔖️1/🪆️subsets/✳️any"
    exdir = find(f"{any_dir}/📚️examples", ex)
    assets = f"{any_dir}/📚️examples/{exdir}/🖼️assets"
    op = [n for n in os.listdir(assets) if n.endswith(".op.semio")][0]
    spr = [n for n in os.listdir(assets) if n.endswith(".spr.semio")][0]
    shared = f"{any_dir}/🖼️assets/{exdir}"
    inner = f"{shared}/{exdir}"
    dsl_rel = f"{exdir}/{exdir}/🗣️.dsl.semio"
    assert os.path.exists(f"{any_dir}/🖼️assets/{dsl_rel}"), dsl_rel
    pack_rel = f"{exdir}/{exdir}/🎒️.pack.semio" if os.path.exists(f"{inner}/🎒️.pack.semio") else f"{exdir}/🎒️.pack.semio"
    assert os.path.exists(f"{any_dir}/🖼️assets/{pack_rel}"), pack_rel
    ts = f"""import {{ readFileSync }} from "node:fs";
import {{ dirname, join }} from "node:path";
import {{ fileURLToPath }} from "node:url";
import {{ describe, expect, it }} from "bun:test";
const here = dirname(fileURLToPath(import.meta.url));
const read = (...segments: string[]) => readFileSync(join(here, ...segments));
describe("{ex}", () => {{
  it("ships a headed DSL primary asset", () => {{
    const text = read("../../../../🖼️assets/{dsl_rel}").toString("utf8");
    expect(text.startsWith("semio norm.{k}.dsl v1\\n")).toBe(true);
    expect(text.length).toBeGreaterThan(64);
  }});
  it("ships an op log of codec-shaped mutation lines", () => {{
    const lines = read("../../🖼️assets/{op}").toString("utf8").split("\\n").filter((line) => line.trim() !== "");
    expect(lines[0]).toBe("semio norm.{k}.op v1");
    const edits = lines.slice(1).filter((line) => !line.startsWith("#")).map((line) => JSON.parse(line) as Record<string, unknown>);
    expect(edits.length).toBeGreaterThanOrEqual(3);
    for (const edit of edits) expect(Object.keys(edit).length).toBeGreaterThanOrEqual(1);
  }});
  it("ships the snapshot asset as the committed pack twin of the DSL", () => {{
    const snapshot = read("../../🖼️assets/{spr}");
    expect(snapshot.length).toBeGreaterThan(64);
    expect(Buffer.compare(snapshot, read("../../../../🖼️assets/{pack_rel}"))).toBe(0);
  }});
}});
"""
    open(f"{any_dir}/📚️examples/{exdir}/🧪️tests/🧩️example/🟦️.ts", "w").write(ts)
    print("ts", k, pack_rel.count("/"))
