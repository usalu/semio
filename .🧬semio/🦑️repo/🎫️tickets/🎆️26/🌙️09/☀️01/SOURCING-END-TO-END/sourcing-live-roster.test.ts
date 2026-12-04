import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";

test("live Sourcing boot and full plans agree with the catalog closure", async () => {
  const workspace = process.cwd(), plugin = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin");
  const provider = JSON.parse(readFileSync(resolve("✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json"), "utf8"));
  const catalog = resolve(workspace, provider.outputRoot), paths = ["🔌️plugins.json", "🎠️playgrounds.json"].map(name => join(catalog, name));
  const hash = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");
  const before = paths.map(hash), previous = process.env.SEMIO_PLUGIN_CATALOG;
  process.env.SEMIO_PLUGIN_CATALOG = catalog;
  const db = new Database(":memory:");
  try {
    const { playgroundComponentClosureV1 } = await import(join(plugin, "🏗️build/🧩️driver-stages/🟦️.ts"));
    const { componentSnapshotPlanV1 } = await import(join(plugin, "🏗️build/🧩️driver-stages/📸️plan/🟦️.ts"));
    const entries = JSON.parse(readFileSync(paths[0]!, "utf8")), playgrounds = JSON.parse(readFileSync(paths[1]!, "utf8"));
    const rows = playgrounds.filter((row: {variant:string}) => row.variant === "sourcing");
    expect(rows.length).toBe(1);
    expect(rows[0].pluginId).toBe("sourcing");
    expect(typeof rows[0].app).toBe("string");
    const oracle = db.query(`with recursive component as (
      select json_extract(value,'$.pluginId') id,value data from json_each(?1)
    ), edge as (
      select c.id source,d.value target,coalesce(json_extract(c.data,'$.extends')=d.value,0) shallow
      from component c,json_each(c.data,'$.dependsOn') d
      union
      select c.id,t.id,0 from component c,json_each(c.data,'$.consumes') topic
      join component t on exists(select 1 from json_each(t.data,'$.contributes') x where x.value=topic.value)
    ), reach(id,shallow) as (
      select ?2,0 union select edge.target,edge.shallow from reach join edge on edge.source=reach.id where reach.shallow=0
    ) select distinct id from reach order by id`).all(JSON.stringify(entries), rows[0].pluginId) as {id:string}[];
    const expected = oracle.map(row => row.id), boot = [...playgroundComponentClosureV1("sourcing", "boot")].sort(), full = [...playgroundComponentClosureV1("sourcing", "full")].sort();
    expect(boot).toEqual(expected);
    expect(full).toEqual(expected);
    expect(boot).toEqual(["sourcing", "sourcing-module-beams", "sourcing-module-slabs", "sourcing-module-windows"]);
    const plan = componentSnapshotPlanV1(workspace, workspace, new Set(full), "prototype");
    const packages = plan.passes.flatMap(pass => pass.packages.map(pkg => ({ workspace: relative(workspace, pass.manifest), name: pkg.name, manifest: relative(workspace, pkg.manifest) })));
    expect(packages.length).toBe(4);
    const expectedPackages = db.query(`select json_extract(value,'$.packageName') name, json_extract(value,'$.cratePath') || '/Cargo.toml' manifest from json_each(?1) where json_extract(value,'$.pluginId') in (select value from json_each(?2)) order by name`).all(JSON.stringify(entries), JSON.stringify(full));
    expect(packages.map(({name, manifest}) => ({name, manifest})).sort((a,b) => a.name.localeCompare(b.name))).toEqual(expectedPackages);
    for (const pkg of packages) expect((Bun.TOML.parse(readFileSync(join(workspace, pkg.manifest), "utf8")) as {package:{name:string}}).package.name).toBe(pkg.name);
    expect(paths.map(hash)).toEqual(before);
    console.log(JSON.stringify({ app: rows[0].app, boot, full, packages, catalogSha256: before }));
  } finally {
    db.close();
    if (previous === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = previous;
  }
});
