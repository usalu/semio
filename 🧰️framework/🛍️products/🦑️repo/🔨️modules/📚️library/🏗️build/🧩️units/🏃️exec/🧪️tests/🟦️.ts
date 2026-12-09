import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {existsSync, mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {unitTargetNameV1, unitSpecsV1} from "../../🏗️emit/🟦️.ts";
import {planUnitsV1, readUnitGraphV1, readUnitsPolicyV1, type UnitGraphV1} from "../../🕸️graph/🟦️.ts";
import {planWitUnitsV1} from "../../🕸️wit/🟦️.ts";
import {runUnitsCommandV1, type UnitsCommandPortsV1} from "../../⌨️command/🟦️.ts";
import policy from "../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const binary = process.env.SEMIO_UNITS_TEST_REPO, artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
const root = (() => {
  let directory = import.meta.dir;
  while (!existsSync(join(directory, "MODULE.bazel")) && dirname(directory) !== directory) directory = dirname(directory);
  return realpathSync(directory);
})();
const hash = (text: string) => createHash("sha256").update(text).digest("hex");
const write = (path: string, text: string) => {mkdirSync(dirname(path), {recursive: true}); writeFileSync(path, text);};
const ports: UnitsCommandPortsV1 = {
  write: () => {}, progress: async () => {}, check: () => {}, signal: new AbortController().signal,
  language: selected => selected ?? "en",
  run: async () => {throw Error("WIT has no external action");},
  files: async () => {throw Error("A WIT action reads its specification");},
};

test.skipIf(!binary || !artifacts)("public physical WIT actions publish exact outputs for both invocation forms", async () => {
  const area = mkdtempSync(join(realpathSync(artifacts!), "wit-exec-")), source = join(area, "s");
  const graphs = (paths: string[], directory: string) => readUnitGraphV1(planWitUnitsV1({
    files: paths, read: path => readFileSync(join(directory, path), "utf8"),
  }, {policy: readUnitsPolicyV1(policy), toolchain: "owned wit parser v1"}).graph);
  const specs = (graph: UnitGraphV1) => {
    for (const [path, text] of Object.entries(unitSpecsV1(planUnitsV1(graph), join(area, "spec")))) write(path, text);
  };
  const path = (id: string) => join(area, "spec", unitTargetNameV1(id) + ".json");
  const invoke = (args: string[]) => Bun.spawnSync([binary!, "units", "exec", ...args], {
    cwd: root, env: {...process.env, SEMIO_LANGUAGE: "en", SEMIO_REPO_PROFILE: "1"}, stdout: "pipe", stderr: "pipe",
    timeout: 10000,
  });
  const retained = (args: string[]) => runUnitsCommandV1(root, ["exec", ...args], ports);
  try {
    for (const [path, text] of Object.entries(fixture.files)) write(join(source, path), text);
    specs(graphs(Object.keys(fixture.files), source));
    const native = join(area, "n"), reference = join(area, "r");
    for (const row of fixture.cases) {
      const options = ["--root", source, "--spec", path(row.id)];
      const result = invoke([...options, "--out-root", native, "--language", "de"]);
      expect(result.exitCode, result.stderr.toString()).toBe(0);
      expect(result.stderr.toString()).toContain("units.native-wit-exec.served");
      expect(result.stderr.toString()).not.toContain("door.load");
      expect(result.stdout.toString()).toContain(row.id);
      await retained([...options, "--out-root", reference]);
      const name = unitTargetNameV1(row.id);
      for (const file of ["out.json", "iface.json"]) {
        expect(readFileSync(join(native, name, file), "utf8")).toBe(readFileSync(join(reference, name, file), "utf8"));
      }
      const out = JSON.parse(readFileSync(join(native, name, "out.json"), "utf8"));
      const iface = JSON.parse(readFileSync(join(native, name, "iface.json"), "utf8"));
      expect(out.outputs).toBe(hash(row.canonical));
      expect(iface.interface).toBe(hash("polyglot-wit-world-v1\n" + row.canonical));
      expect(JSON.parse(iface.artifact)).toEqual(row.artifact);
    }
    const [types, app] = fixture.cases;
    const typeReceipt = join(native, unitTargetNameV1(types!.id), "iface.json");
    const options = ["--root", source, "--spec", path(app!.id), "--iface-dep", typeReceipt];
    const out = join(area, "b", "out.json"), iface = join(area, "b", "iface.json");
    const result = invoke([...options, "--out", out, "--iface", iface]);
    expect(result.exitCode, result.stderr.toString()).toBe(0);
    expect(result.stderr.toString()).toContain("units.native-wit-exec.served");
    expect(readFileSync(out, "utf8")).toBe(readFileSync(join(native, unitTargetNameV1(app!.id), "out.json"), "utf8"));
    expect(readFileSync(iface, "utf8")).toBe(readFileSync(join(native, unitTargetNameV1(app!.id), "iface.json"), "utf8"));
    write(join(source, "app/world.wit"), fixture.invalid);
    const invalid = invoke([...options, "--out", out, "--iface", iface]);
    expect(invalid.exitCode, invalid.stderr.toString()).toBe(1);
    expect(invalid.stdout.toString()).toContain(fixture.diagnostic);
    const rejected = join(area, "rf", "out.json"), rejectedInterface = join(area, "rf", "iface.json");
    await expect(retained([...options, "--out", rejected, "--iface", rejectedInterface])).rejects.toThrow();
    expect(readFileSync(out, "utf8")).toBe(readFileSync(rejected, "utf8"));
    expect(readFileSync(iface, "utf8")).toBe(readFileSync(rejectedInterface, "utf8"));
    const misplaced = invoke([...options.slice(0, -1), iface, "--out", join(area, "bad", "out.json")]);
    expect(misplaced.exitCode).toBe(2);
    expect(existsSync(join(area, "bad", "out.json"))).toBe(false);
    if (process.platform !== "win32") {
      const link = join(area, "redirect");
      symlinkSync(join(area, "b"), link, "dir");
      const attempted = invoke([...options, "--out", join(link, "escaped.json")]);
      expect(attempted.exitCode).toBe(2);
      expect(existsSync(join(area, "b", "escaped.json"))).toBe(false);
    }
  } finally {rmSync(area, {recursive: true, force: true});}
}, 30000);

for (const [site, expected] of [
  ["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema", ">10"],
  ["🧰️framework/🛍️products/💻️os/🧪️testing/🧩️jcoprobe/👽️guest/📦️packages/🦀️rust/🧬️schema", "1"],
] as const) test.skipIf(!binary || !artifacts)(`public native and retained WIT receipts agree on ${site}`, async () => {
  const directory = join(root, site);
  const names = (await Array.fromAsync(new Bun.Glob("*.wit").scan({cwd: directory}))).sort();
  const graph = readUnitGraphV1(planWitUnitsV1({files: names, read: path => readFileSync(join(directory, path), "utf8")},
    {policy: readUnitsPolicyV1(policy), toolchain: "owned wit parser v1"}).graph);
  expect(graph.units.length).toBe(1);
  if (expected === "1") expect(names.length).toBe(1);
  else expect(names.length).toBeGreaterThan(10);
  const area = mkdtempSync(join(realpathSync(artifacts!), "wit-tracked-"));
  try {
    const plan = planUnitsV1(graph);
    const spec = Object.entries(unitSpecsV1(plan, area))[0]!;
    write(...spec);
    const common = ["--spec", spec[0], "--root", directory, "--language", "en"];
    const n = join(area, "n"), r = join(area, "r");
    const result = Bun.spawnSync([binary!, "units", "exec", ...common, "--out-root", n], {
      cwd: root, env: {...process.env, SEMIO_REPO_PROFILE: "1"}, stdout: "pipe", stderr: "pipe", timeout: 10000,
    });
    let retained = 0;
    try {await runUnitsCommandV1(root, ["exec", ...common, "--out-root", r], ports);}
    catch {retained = 1;}
    expect(result.exitCode, result.stdout.toString() + result.stderr.toString()).toBe(retained);
    if (expected === "1") expect(result.exitCode).toBe(0);
    expect(result.stderr.toString()).toContain("units.native-wit-exec.served");
    const target = unitTargetNameV1(graph.units[0]!.id);
    for (const file of ["out.json", "iface.json"]) {
      expect(readFileSync(join(n, target, file), "utf8")).toBe(readFileSync(join(r, target, file), "utf8"));
    }
  } finally {rmSync(area, {recursive: true, force: true});}
}, 30000);

test.skipIf(!binary || !artifacts || process.platform === "win32")("SIGTERM during native WIT input processing retains the predecessor receipts", async () => {
  const area = mkdtempSync(join(realpathSync(artifacts!), "wit-cancel-")), source = join(area, "s");
  try {
    const initial = fixture.files["types/values.wit"];
    write(join(source, "source.wit"), initial);
    const plan = planUnitsV1(readUnitGraphV1(planWitUnitsV1({files: ["source.wit"], read: () => initial},
      {policy: readUnitsPolicyV1(policy), toolchain: "owned wit parser v1"}).graph));
    const spec = Object.entries(unitSpecsV1(plan, area))[0]!;
    write(...spec);
    write(join(source, "source.wit"), initial + "/*" + " ".repeat(7 * 1024 * 1024) + "*/");
    const out = join(area, "out.json"), iface = join(area, "iface.json");
    write(out, "prior output"); write(iface, "prior interface");
    const child = Bun.spawn([binary!, "units", "exec", "--spec", spec[0], "--root", source, "--out", out, "--iface", iface],
      {cwd: root, env: {...process.env, SEMIO_LANGUAGE: "en", SEMIO_REPO_PROFILE: "1"}, stdout: "pipe", stderr: "pipe"});
    const reader = child.stderr.getReader();
    const decoder = new TextDecoder();
    let stderr = "";
    while (!stderr.includes("units.native-wit-exec.started")) {
      const row = await reader.read();
      if (row.done) break;
      stderr += decoder.decode(row.value, {stream: true});
    }
    expect(stderr).toContain("units.native-wit-exec.started");
    child.kill("SIGTERM");
    expect(await child.exited).toBe(130);
    expect(readFileSync(out, "utf8")).toBe("prior output");
    expect(readFileSync(iface, "utf8")).toBe("prior interface");
  } finally {rmSync(area, {recursive: true, force: true});}
}, 10000);
