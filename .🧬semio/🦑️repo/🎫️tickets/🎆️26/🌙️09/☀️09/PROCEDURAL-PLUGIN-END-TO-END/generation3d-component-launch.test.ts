import { Database } from "bun:sqlite";
import { serialFinalUnitGrowthV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🟦️.ts";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { generation3dArguments, generation3dPin, generation3dRequireSnapshotPlan, generation3dRequireSerialEnvironment, generation3dSerialOwners } from "./generation3d-component-launch";

test("the fixed closure requires the canonical prototype emitter pin", () => {
  const pin = ["a", "b", "c"].map(x => x.repeat(64)).join(":");
  expect(generation3dPin(["--published-emitter", pin], "prototype", "darwin")).toMatchObject({ mode: "prototype", platform: "darwin", binarySha256: "a".repeat(64) });
  for (const [args, mode, platform] of [[[], "prototype", "darwin"], [["--published-emitter", pin, "--fresh-lane"], "prototype", "darwin"], [["--published-emitter", "bad"], "prototype", "darwin"], [["--published-emitter", pin], "release", "darwin"], [["--published-emitter", pin], "prototype", "unknown"]] as const) {
    expect(() => generation3dPin(args, mode, platform)).toThrow();
  }
});

test("the normal component driver requests a managed source snapshot", () => {
  const source = readFileSync(new URL("./generation3d-component-launch.ts", import.meta.url), "utf8");
  expect(source).toMatch(/buildComponentClosureV1\(this\.repoRoot, ids, \{[^}]*snapshotSources: true[^}]*\}\)/);
});


test("serial selection preserves the complete plan and rejects drift", () => {
  const fixture = JSON.parse(readFileSync(new URL("./generation3d-serial-fixture.json", import.meta.url), "utf8"));
  const singleton = (id: string) => ({ passes: fixture.full.passes.map((p: any) => ({ ...p, packages: p.packages.filter((x: any) => fixture.workspaces.find((w: any) => w.manifest === p.manifest).pluginIds[x.name] === id) })).filter((p: any) => p.packages.length) });
  expect(generation3dSerialOwners(fixture.full, fixture.workspaces, new Set(fixture.expected), singleton)).toEqual(fixture.expected);
  expect(() => generation3dSerialOwners(fixture.full, fixture.workspaces, new Set(fixture.expected), () => ({passes: []}))).toThrow();
  expect(() => generation3dSerialOwners({...fixture.full, stageAfter: {p2:["p1"]}}, fixture.workspaces, new Set(fixture.expected), singleton)).toThrow();
  expect(() => generation3dSerialOwners(fixture.full, fixture.workspaces, new Set(["A", "B"]), singleton)).toThrow();
});


test("SQLite independently confirms fixture order and the actual serial selector rejects contract violations", () => {
  const fixture = JSON.parse(readFileSync(new URL("./generation3d-serial-fixture.json", import.meta.url), "utf8"));
  const db = new Database(":memory:");
  db.run("create table owners (pass integer, package integer, id text)");
  fixture.full.passes.forEach((pass: any, i: number) => pass.packages.forEach((pkg: any, j: number) => db.run("insert into owners values (?, ?, ?)", [i, j, fixture.workspaces.find((w: any) => w.manifest === pass.manifest).pluginIds[pkg.name]])));
  expect(db.query("select id from owners order by pass, package").all().map((row: any) => row.id)).toEqual(fixture.expected);
  db.close();
  const input = {mode: "finals", tokens: 1, passes: 1, jobs: 0, dependencies: 0, remote: 0, parent: true};
  expect(serialFinalUnitGrowthV1(input)).toBe(true);
  for (const change of [{tokens: 2}, {passes: 2}, {jobs: 1}, {dependencies: 1}, {remote: 1}, {parent: false}]) expect(serialFinalUnitGrowthV1({...input, ...change})).toBe(false);
});


test("one explicit discovery projects canonical full and singleton plans", async () => {
  const { componentPassPlanV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
  const root = join(process.cwd(), "missing-component-inventory-root");
  const workspaces: { manifest: string; packages: string[]; manifests: Record<string, string>; pluginIds: Record<string, string> }[] = [
    { manifest: join(root, "first", "Cargo.toml"), packages: ["a", "b"], manifests: { a: join(root, "a", "Cargo.toml"), b: join(root, "b", "Cargo.toml") }, pluginIds: { a: "A", b: "B" } },
    { manifest: join(root, "second", "Cargo.toml"), packages: ["c"], manifests: { c: join(root, "c", "Cargo.toml") }, pluginIds: { c: "C" } },
  ];
  const selected = new Set(["A", "B", "C"]);
  const full = componentPassPlanV1(root, selected, "prototype", workspaces);
  expect(full.passes.map(pass => pass.id)).toEqual(["prototype-00", "prototype-01"]);
  const singleton = (id: string) => componentPassPlanV1(root, new Set([id]), "prototype", workspaces);
  expect(generation3dSerialOwners(full, workspaces, selected, singleton)).toEqual(["A", "B", "C"]);
  expect(() => singleton("unknown")).toThrow("Release plan names no discovered component: unknown");
});

test("current catalog singleton plans exactly cover the full closure", async () => {
  const previous = process.env.SEMIO_PLUGIN_CATALOG;
  process.env.SEMIO_PLUGIN_CATALOG = `${process.cwd()}/✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`;
  try {
    const { playgroundComponentClosureV1 } = await import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/🟦️.ts");
    const { componentPassPlanV1, componentWorkspacesV1 } = await import("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/🦀️cargo/🟦️.ts");
    const ids = playgroundComponentClosureV1("generation3d", "full"), root = process.cwd();
    const workspaces = componentWorkspacesV1(root), plan = componentPassPlanV1(root, ids, "prototype", workspaces);
    expect(plan).toEqual(componentPassPlanV1(root, ids, "prototype"));
    const owners = generation3dSerialOwners(plan, workspaces, ids, id => componentPassPlanV1(root, new Set([id]), "prototype", workspaces));
    expect(owners.length).toBe(ids.size);
    expect(owners.length).toBeGreaterThan(0);
  } finally { if (previous === undefined) delete process.env.SEMIO_PLUGIN_CATALOG; else process.env.SEMIO_PLUGIN_CATALOG = previous; }
}, 300000);


test("retained checkout arguments are serial only and require the complete lowercase digest", () => {
  const digest = "a".repeat(64), pin = ["--published-emitter", "pin"];
  expect(generation3dArguments(["--serial-closure", "--retained-snapshot", digest, ...pin])).toEqual({serial: true, digest, pin});
  expect(generation3dArguments(["--serial-closure", ...pin])).toEqual({serial: true, pin});
  for (const bad of ["", "a".repeat(63), "a".repeat(65), "A".repeat(64), "g".repeat(64)]) expect(() => generation3dArguments(["--serial-closure", "--retained-snapshot", bad, ...pin])).toThrow();
  expect(() => generation3dArguments(["--retained-snapshot", digest, ...pin])).toThrow();
  expect(() => generation3dPin(generation3dArguments(["--serial-closure", ...pin, "--retained-snapshot", digest]).pin, "prototype", "darwin")).toThrow();
});

test("retained full plan must match every live field in order", () => {
  const fixture = JSON.parse(readFileSync(new URL("./generation3d-serial-fixture.json", import.meta.url), "utf8"));
  const live = fixture.full, equal = JSON.parse(JSON.stringify(live));
  const changed = JSON.parse(JSON.stringify(live));
  changed.passes[0].packages[0].name += "-different";
  const db = new Database(":memory:");
  const compare = db.query("select json(?) = json(?) as same");
  expect((compare.get(JSON.stringify(live), JSON.stringify(equal)) as any).same).toBe(1);
  expect((compare.get(JSON.stringify(live), JSON.stringify(changed)) as any).same).toBe(0);
  db.close();
  expect(() => generation3dRequireSnapshotPlan(live, equal)).not.toThrow();
  expect(() => generation3dRequireSnapshotPlan(live, changed)).toThrow("differs");
  expect(() => generation3dRequireSnapshotPlan(live, {...equal, jobs: ["unexpected"]})).toThrow("differs");
});

test("retained checkout requires managed custody, exact receipt and full plan before singleton builds", () => {
  const source = readFileSync(new URL("./generation3d-component-launch.ts", import.meta.url), "utf8");
  const branch = source.slice(source.indexOf("if (digest !== undefined)"), source.indexOf("for (const id of owners)"));
  const steps = ["checkoutSnapshotOfV1(root, this.repoRoot)", "await holdCheckoutSnapshotV1(this.repoRoot, id)", "await requireCheckoutSnapshotRootV1(root, this.repoRoot)", "receipt.digest !== digest", "componentSnapshotPlanV1(this.repoRoot, root, ids, mode)", "requirePlan()"];
  let previous = -1;
  for (const step of steps) { const next = branch.indexOf(step); expect(next).toBeGreaterThan(previous); previous = next; }
  expect(branch).toContain("} else {");
  expect(branch.indexOf("prepareComponentCutCandidatesV1(this.repoRoot")).toBeGreaterThan(branch.indexOf("} else {"));
  expect(source).toContain("snapshotSources: snapshot.root, serialCompilerGrowth: true");
  expect(source).toContain("facts.sourceVerdict?.kind !== \"current\"");
});

test("serial closure also accepts the protected native-only route", () => {
  const cases = [
    { mode: "finals", jobs: "1" },
    { mode: "never", jobs: "1" },
    { mode: "never", jobs: "2" },
    { mode: "distribute", jobs: "1" },
    { mode: null, jobs: "1" },
    { mode: "finals", jobs: null },
  ];
  const db = new Database(":memory:");
  try {
    const query = db.query<{ allowed: number }, [string | null, string | null]>("select coalesce(?1 in ('finals', 'never') and ?2 = '1', 0) as allowed");
    for (const { mode, jobs } of cases) {
      const allowed = query.get(mode, jobs)?.allowed === 1;
      const run = () => generation3dRequireSerialEnvironment(mode ?? undefined, jobs ?? undefined);
      if (allowed) {
        expect(run).not.toThrow();
        expect(serialFinalUnitGrowthV1({ mode: mode!, tokens: 1, passes: 1, jobs: 0, dependencies: 0, remote: 0, parent: true })).toBe(true);
      } else {
        expect(run).toThrow();
      }
    }
  } finally { db.close(); }
});
