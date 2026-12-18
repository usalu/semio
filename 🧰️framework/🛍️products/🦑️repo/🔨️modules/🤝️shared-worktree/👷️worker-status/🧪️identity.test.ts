import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {mkdtempSync, readFileSync, readdirSync, rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {execFileSync} from "node:child_process";
import {publishIdentityV1, readFleetIdentitiesV1, readIdentityV1, startIdentityPublisherV1} from "./🟨️identity.mjs";
import fixture from "./🧪️identity.json";
import schema from "./🧬️identity.json";

const validate = new Ajv2020({allErrors: true}).compile(schema);

const read = (row: (typeof fixture.cases)[number]) => readIdentityV1({
  origin: row.origin, platform: row.platform as "macos", nowMs: fixture.nowMs, environment: row.environment, hostName: row.hostName, cpuModel: row.cpuModel,
  memoryBytes: row.memoryBytes, interfaces: row.interfaces as any, diskRoot: tmpdir(),
  run: async (command, args) => (row.commands as unknown as Record<string, string | null>)[[command, ...args].join(" ")] ?? (row.commands as unknown as Record<string, string | null>)[command] ?? null,
  file: async path => (row.files as Record<string, string>)[path] ?? null
});

for (const row of fixture.cases) {
  test(`the identity of a ${row.name} machine is read from command outputs as the fixture expects and matches its schema`, async () => {
    const identity = await read(row);
    expect(validate(identity)).toBe(true);
    expect(identity).toMatchObject({version: 1, origin: row.origin, name: `semio-${row.origin}`, platform: row.platform, atMs: fixture.nowMs, ...row.expected});
    expect(identity.hardware.diskBytes).toBeGreaterThan(0);
    expect(JSON.stringify(identity)).not.toMatch(/password|enc_id/iu);
  });
}

test("an identity is published atomically under origins/<origin>/identity.json and read back by origin", async () => {
  const root = mkdtempSync(join(tmpdir(), "identity-"));
  try {
    const identity = await read(fixture.cases[0]!);
    const path = await publishIdentityV1({storeRoot: root, identity});
    expect(path).toBe(join(root, "v1", "origins", "g1-server", "identity.json"));
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual(identity);
    expect(readdirSync(join(root, "v1", "origins", "g1-server")).filter(name => name.endsWith(".tmp"))).toEqual([]);
    expect(await readFleetIdentitiesV1({storeRoot: root})).toEqual({"g1-server": identity});
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the publisher writes at start and every period, stops on abort and reports a failed round without stopping", async () => {
  const written: string[] = [], failures: unknown[] = [], stop = new AbortController();
  let fail = false;
  await startIdentityPublisherV1({target: () => ({storeRoot: "/store", origin: "g1-m01"}), signal: stop.signal, policy: {publishMs: 20, staleMs: 1, commandMs: 1}, failed: error => failures.push(error),
    read: async ({origin}) => ({origin}) as any, publish: async ({identity}) => {if (fail) throw Error("disk"); written.push(identity.origin); return "";}});
  expect(written).toEqual(["g1-m01"]);
  fail = true;
  await Bun.sleep(80);
  expect(failures.length).toBeGreaterThan(0);
  fail = false;
  await Bun.sleep(60);
  const count = written.length;
  expect(count).toBeGreaterThan(1);
  stop.abort();
  await Bun.sleep(60);
  expect(written.length).toBe(count);
});

test.skipIf(process.platform !== "darwin")("on macOS the names and the RustDesk ID equal what scutil and rustdesk report directly", async () => {
  const identity = await readIdentityV1({origin: "g1-server"});
  const direct = (name: string) => {try {return execFileSync("scutil", ["--get", name], {encoding: "utf8"}).trim();} catch {return null;}};
  expect(identity.names).toEqual({computer: direct("ComputerName"), local: direct("LocalHostName"), host: direct("HostName")});
  const rustdesk = "/Applications/RustDesk.app/Contents/MacOS/RustDesk";
  const id = (() => {try {return execFileSync(rustdesk, ["--get-id"], {encoding: "utf8", timeout: 5000}).trim();} catch {return null;}})();
  expect(identity.rustdeskId).toBe(id);
  expect(validate(identity)).toBe(true);
});
