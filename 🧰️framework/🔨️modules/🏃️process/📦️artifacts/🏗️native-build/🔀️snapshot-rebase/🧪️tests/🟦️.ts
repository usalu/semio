import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import depinfo from "./🧫️fixtures/🔣️depinfo.json" with {type: "json"};
import scenario from "./🧫️fixtures/🔣️scenario.json" with {type: "json"};
import crates from "./🧫️fixtures/🔣️crates.json" with {type: "json"};
import {announcedSnapshotRebaseV1, parseDepInfoV1, rebaseBuildDirectoryToSnapshotV1, rebaseDepInfoV1} from "../🟦️.ts";

const marker = "semio-snapshot-root.json", never = () => {};

function toolchain(): string {
  for (let at = import.meta.dirname; ; at = dirname(at)) {
    const file = join(at, "rust-toolchain.toml");
    if (existsSync(file)) return /channel\s*=\s*"([^"]+)"/.exec(readFileSync(file, "utf8"))![1]!;
    if (dirname(at) === at) throw Error("rust-toolchain.toml not found");
  }
}

test("dep-info paths below the old root are renamed and everything else is kept byte for byte", () => {
  const input = Buffer.from(depinfo.input, "hex"), output = rebaseDepInfoV1(input, depinfo.to)!;
  expect(output.toString("hex")).toBe(depinfo.output);
  expect(parseDepInfoV1(output)!.entries[0]!.path).toBe(depinfo.to + "/lib.rs");
  expect(rebaseDepInfoV1(input, "/elsewhere/c/root")).toBe(input);
  expect(rebaseDepInfoV1(input, "/live/checkout", depinfo.from)!.toString("utf8")).toContain("/live/checkout/lib.rs");
  expect(rebaseDepInfoV1(output, depinfo.to)).toBe(output);
  expect(rebaseDepInfoV1(Buffer.from("not dep-info"), depinfo.to)).toBeUndefined();
  expect(rebaseDepInfoV1(input.subarray(0, 20), depinfo.to)).toBeUndefined();
});

test("a build directory is rebased once, recorded in its marker, cancellable and bounded", async () => {
  const directory = mkdtempSync(join(tmpdir(), "rebase-unit-")), fingerprint = join(directory, "prototype", "build", "demo", "h", "fingerprint");
  try {
    mkdirSync(fingerprint, {recursive: true});
    writeFileSync(join(fingerprint, "dep-lib-demo"), Buffer.from(depinfo.input, "hex"));
    writeFileSync(join(directory, marker), JSON.stringify({version: 1, root: depinfo.from}));
    const cancelled = new AbortController();
    cancelled.abort();
    await expect(rebaseBuildDirectoryToSnapshotV1({buildDirectory: directory, root: depinfo.to, check: () => cancelled.signal.throwIfAborted()})).rejects.toThrow();
    expect(readFileSync(join(fingerprint, "dep-lib-demo")).toString("hex")).toBe(depinfo.input);
    expect(await rebaseBuildDirectoryToSnapshotV1({buildDirectory: directory, root: depinfo.to, check: never})).toEqual({scanned: 1, rewritten: 1, invalidated: 0, from: depinfo.from});
    expect(readFileSync(join(fingerprint, "dep-lib-demo")).toString("hex")).toBe(depinfo.output);
    expect(JSON.parse(readFileSync(join(directory, marker), "utf8"))).toEqual({version: 1, root: depinfo.to});
    expect(await rebaseBuildDirectoryToSnapshotV1({buildDirectory: directory, root: depinfo.to, check: never})).toEqual({scanned: 1, rewritten: 0, invalidated: 0, from: depinfo.to});
  } finally {rmSync(directory, {recursive: true, force: true});}
});

test("without a marker sibling dep-info is renamed and only unreadable dep-info is dropped", async () => {
  const directory = mkdtempSync(join(tmpdir(), "rebase-unit-")), fingerprint = join(directory, "build", "demo", "h", "fingerprint");
  try {
    mkdirSync(fingerprint, {recursive: true});
    writeFileSync(join(fingerprint, "dep-lib-demo"), Buffer.from(depinfo.input, "hex"));
    writeFileSync(join(fingerprint, "dep-lib-other"), Buffer.from("garbage"));
    writeFileSync(join(fingerprint, "demo.json"), "{}");
    expect(await rebaseBuildDirectoryToSnapshotV1({buildDirectory: directory, root: depinfo.to, check: never})).toEqual({scanned: 2, rewritten: 1, invalidated: 1, from: undefined});
    expect(readdirSync(fingerprint).sort()).toEqual(["demo.json", "dep-lib-demo"]);
    expect(readFileSync(join(fingerprint, "dep-lib-demo")).toString("hex")).toBe(depinfo.output);
  } finally {rmSync(directory, {recursive: true, force: true});}
});

async function build(rebase: boolean, recorded: boolean): Promise<boolean[]> {
  const work = mkdtempSync(join(tmpdir(), "rebase-cargo-")), parent = join(work, "c"), shared = join(work, "build");
  const environment = {...process.env, RUSTUP_TOOLCHAIN: toolchain(), CARGO_TARGET_DIR: join(work, "target"), CARGO_BUILD_BUILD_DIR: shared, CARGO_TERM_COLOR: "never", RUSTC: "rustc", RUSTC_WRAPPER: "", CARGO_BUILD_RUSTC_WRAPPER: ""};
  try {
    const compiled: boolean[] = [];
    for (const step of scenario.steps) {
      const root = join(parent, step.snapshot);
      if (step.from === null) for (const [name, content] of Object.entries(scenario.files)) {mkdirSync(dirname(join(root, name)), {recursive: true}); writeFileSync(join(root, name), content);}
      else cpSync(join(parent, step.from), root, {recursive: true});
      if (step.edited) for (const [name, content] of Object.entries(scenario.edit)) writeFileSync(join(root, name), content);
      if (rebase && (recorded || step.from !== null)) await rebaseBuildDirectoryToSnapshotV1({buildDirectory: shared, root, check: never});
      const result = spawnSync("cargo", ["build", "--manifest-path", join(root, "Cargo.toml"), ...scenario.cargoFlags], {env: environment, encoding: "utf8"});
      expect(result.status, result.stderr).toBe(0);
      compiled.push(result.stderr.includes(scenario.compiledMarker));
    }
    return compiled;
  } finally {rmSync(work, {recursive: true, force: true});}
}

test("without a rebase Cargo declares the unit of a later snapshot fresh and the changed lib root is never compiled", async () => {
  expect(await build(false, true)).toEqual(scenario.steps.map(step => step.compilesWithoutRebase));
}, 240000);

for (const recorded of [true, false]) test(`with a rebase real Cargo recompiles the changed lib root and keeps an unchanged unit fresh (${recorded ? "marker recorded" : "no marker"})`, async () => {
  expect(await build(true, recorded)).toEqual(scenario.steps.map(step => step.compiles));
}, 240000);

for (const removed of [false, true]) test(`a later snapshot rebuilds the changed crate and its dependent and keeps an unrelated one fresh, earlier snapshot ${removed ? "removed" : "present"}`, async () => {
  const work = mkdtempSync(join(tmpdir(), "rebase-crates-")), shared = join(work, "build");
  const environment = {...process.env, RUSTUP_TOOLCHAIN: toolchain(), CARGO_TARGET_DIR: join(work, "target"), CARGO_BUILD_BUILD_DIR: shared, CARGO_TERM_COLOR: "never", RUSTC: "rustc", RUSTC_WRAPPER: "", CARGO_BUILD_RUSTC_WRAPPER: ""};
  const build = async (snapshot: string, changed: boolean): Promise<string[]> => {
    const root = join(work, "c", snapshot);
    for (const [name, content] of Object.entries({...crates.files, ...(changed ? crates.edit : {})})) {mkdirSync(dirname(join(root, name)), {recursive: true}); writeFileSync(join(root, name), content);}
    await rebaseBuildDirectoryToSnapshotV1({buildDirectory: shared, root, check: never});
    const result = spawnSync("cargo", ["build", "--manifest-path", join(root, "Cargo.toml"), ...scenario.cargoFlags], {env: environment, encoding: "utf8"});
    expect(result.status, result.stderr).toBe(0);
    return [...result.stderr.matchAll(/Compiling (\S+)/gu)].map(match => match[1]!).sort();
  };
  try {
    expect(await build("one", false)).toEqual(["changed", "dependent", "unrelated"]);
    if (removed) rmSync(join(work, "c", "one"), {recursive: true});
    expect(await build("two", true)).toEqual(["changed", "dependent"]);
    expect(await build("three", true)).toEqual([]);
  } finally {rmSync(work, {recursive: true, force: true});}
}, 240000);

test("every run says its counts in the languages asked for, also when nothing had to change", async () => {
  const directory = mkdtempSync(join(tmpdir(), "rebase-unit-")), said: string[] = [];
  try {
    await announcedSnapshotRebaseV1({buildDirectory: directory, root: depinfo.to, check: never, languages: ["en", "de"], say: line => said.push(line)});
    expect(said).toEqual(["[cargo-snapshot] 0 compiled units read, 0 re-pointed at the current source tree, 0 dropped", "[cargo-snapshot] 0 übersetzte Einheiten gelesen, 0 auf den aktuellen Quellstand umgesetzt, 0 verworfen"]);
  } finally {rmSync(directory, {recursive: true, force: true});}
});
