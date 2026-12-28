/** 🧪️ Contract: every run of `mount` gives the frozen table, the independent table and a schema-valid one; a made-up `mount` that fails, hangs, prints nothing or stops in the middle never says "not mounted".
 * @see ./🔣️.json */
import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import vectors from "./🔣️.json" with { type: "json" };
import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { judgeMountTableV1, mountsBelowV1, mountStateV1, readMountTableSyncV1, type MountRunV1, type MountTableV1 } from "../🟦️.ts";

const tables = () => vectors.cases.map(row => judgeMountTableV1(row.run as MountRunV1, row.platform));

test("every case equals the frozen table, the independent table and the schema", () => {
  const oracle = Bun.spawnSync(["python3", "-I", join(import.meta.dirname, "🐍️.py")], { stdin: Buffer.from(JSON.stringify(vectors)) });
  expect(oracle.exitCode, oracle.stderr.toString()).toBe(0);
  const valid = new Ajv({ strict: true }).compile({ definitions: schema.definitions, $ref: "#/definitions/Table" });
  const found = tables();
  vectors.cases.forEach((row, index) => { expect(found[index], row.name).toEqual(row.table as MountTableV1); expect(valid(found[index]), row.name).toBe(true); });
  const answers = vectors.queries.map(query => {
    const made = query as { fails?: Record<string, string>; links?: Record<string, string> };
    const real = (path: string) => {
      const code = made.fails?.[path];
      if (code !== undefined) throw Object.assign(Error(code), { code });
      return made.links?.[path] ?? (path === query.path ? query.real : path);
    }, below = mountsBelowV1(found[query.case]!, query.path, real);
    return { state: mountStateV1(found[query.case]!, query.path, real), below: below.kind === "listed" ? below.paths : null };
  });
  expect(answers).toEqual(vectors.queries.map(query => ({ state: query.state, below: query.below })) as never);
  expect(JSON.parse(oracle.stdout.toString())).toEqual({ tables: found, answers });
});

test.each([
  ["fails", "process.exit(1)", "failed"],
  ["times out", "setTimeout(()=>{},30000)", "timeout"],
  ["prints nothing", "process.exit(0)", "empty"],
  ["prints a cut-off table", "process.stdout.write('/dev/a on / (apfs, local)\\n/dev/b on /x (ap')", "cut-off"],
])("a made-up mount that %s leaves the state unknown", (_name, script, reason) => {
  const table = readMountTableSyncV1(2000, { program: process.execPath, args: ["-e", script], platform: "darwin" });
  expect(mountStateV1(table, "/x")).toEqual({ kind: "unknown", reason: reason as never });
});

const tableWith = (path: string): MountTableV1 => ({ kind: "read", rows: [{ device: "x", path: "/", type: "apfs" }, { device: "y", path, type: "apfs" }] });

test.skipIf(process.platform === "win32")("a mount point is found through a symlinked parent when its last part is missing", () => {
  const scratch = realpathSync.native(mkdtempSync(join(tmpdir(), "semio-mounts-")));
  try {
    mkdirSync(join(scratch, "real"));
    symlinkSync(join(scratch, "real"), join(scratch, "link"));
    expect(mountStateV1(tableWith(join(scratch, "real", "m")), join(scratch, "link", "m"))).toEqual({ kind: "mounted" });
  } finally { rmSync(scratch, { recursive: true, force: true }); }
});

test.skipIf(process.platform !== "darwin")("another case of the same folder is the same mount point", () => {
  const scratch = realpathSync.native(mkdtempSync(join(tmpdir(), "semio-mounts-")));
  try {
    mkdirSync(join(scratch, "Volume"));
    expect(mountStateV1(tableWith(join(scratch, "Volume")), join(scratch, "vOLUME"))).toEqual({ kind: "mounted" });
    expect(mountsBelowV1(tableWith(join(scratch, "Volume")), scratch.toUpperCase())).toEqual({ kind: "listed", paths: [join(scratch, "Volume")] });
  } finally { rmSync(scratch, { recursive: true, force: true }); }
});

test.skipIf(process.platform === "win32")("this machine's table is read and has its root", () => {
  expect(mountStateV1(readMountTableSyncV1(), "/")).toEqual({ kind: "mounted" });
});
