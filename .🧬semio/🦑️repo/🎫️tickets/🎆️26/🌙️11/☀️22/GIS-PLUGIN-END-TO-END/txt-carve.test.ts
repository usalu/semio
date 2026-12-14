import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import fixture from "./txt-carve.fixture.json";

test("TXT application dispatch belongs to the separate surface units", () => {
  const manifest = Bun.TOML.parse(readFileSync(join(fixture.aggregate, "Cargo.toml"), "utf8")) as any;
  const aggregate = readFileSync(join(fixture.aggregate, "🦀️.rs"), "utf8");
  const mirror = readFileSync(join(fixture.aggregate, "🪞️mirror/🦀️.rs"), "utf8");
  for (const concrete of ["VcsArtifactApp<EditorApp<", "VcsArtifactApp<ViewerApp<"]) expect(aggregate).not.toContain(concrete);
  for (const source of ["✏️editor/🦀️.rs", "👁️viewer/🦀️.rs"]) expect(mirror).not.toContain(source);
  const db = new Database(":memory:");
  db.run("create table owners (name text, variant text, owner text)");
  for (const row of fixture.units) {
    const surface = Bun.TOML.parse(readFileSync(join(row.dir, "Cargo.toml"), "utf8")) as any;
    const source = readFileSync(join(row.dir, "🦀️.rs"), "utf8");
    expect(surface.package.name).toBe(row.name);
    expect(manifest.dependencies[row.name]).toBeDefined();
    expect(source).toContain("pub enum " + row.owner + ": PluginApp");
    expect(source).toContain(`VcsArtifactApp<${row.variant}App<`);
    expect(source).toContain(`${row.variant}(${row.owner.slice(0, -1)})`);
    expect(Buffer.byteLength(join(process.cwd(), row.dir, "Cargo.toml"))).toBeLessThanOrEqual(256);
    expect(aggregate).toContain(row.variant + "(" + row.owner + ")");
    db.query("insert into owners values (?, ?, ?)").run(row.name, row.variant, row.owner);
  }
  expect(db.query("select name, variant, owner from owners order by name").all()).toEqual([...fixture.units].sort((a,b)=>a.name.localeCompare(b.name)).map(({name,variant,owner})=>({name,variant,owner})));
  db.close();
});

test("TXT workspace and Terrain locks resolve each owned surface", () => {
  const locks = [
    "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/Cargo.lock",
    "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/Cargo.lock",
  ];
  for (const [index, path] of locks.entries()) {
    const lock = Bun.TOML.parse(readFileSync(path, "utf8")) as any;
    const packages = new Map<string, any>(lock.package.map((p: any) => [p.name, p]));
    const aggregate = packages.get("semio-s-artifact-stdio-txt-tests");
    for (const row of fixture.units) {
      const manifest = Bun.TOML.parse(readFileSync(join(row.dir, "Cargo.toml"), "utf8")) as any;
      const names = [...Object.keys(manifest.dependencies), ...(index === 0 ? Object.keys(manifest["dev-dependencies"] ?? {}) : [])].map(n => n === "pack" ? "semio-framework-pack" : n);
      const expected = [...new Set(names)].sort();
      expect(aggregate.dependencies).toContain(row.name);
      expect(packages.get(row.name).dependencies).toEqual(expected);
      for (const name of expected) expect(packages.has(name)).toBe(true);
    }
  }
});
