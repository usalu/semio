import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {execFileSync} from "node:child_process";
import {mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import type {AccountPortsV1} from "./🟨️accounts.mjs";
import {accountsCatalogV1, accountsPathV1, assertAccountsPrivateV1, fleetLoginsMarkdownV1, fleetLoginsV1, publishAccountsV1, readAccountsSaltV1, readAccountsV1, readFleetAccountsV1, redactAccountsV1, revealAccountV1, startAccountsPublisherV1} from "./🟨️accounts.mjs";
import fixture from "./🧪️accounts.json";
import schema from "./🧬️accounts.json";

const ajv = new Ajv2020({allErrors: true}), validate = ajv.compile(schema), validateReveal = ajv.compile({...schema.$defs.reveal, $defs: schema.$defs});
const email = ["fixture.worker", "example.invalid"].join("@"), ADDRESS = /[^\s@"]+@[^\s@"]+/u;
const jwt = (claims: unknown) => ["e30", Buffer.from(JSON.stringify(claims)).toString("base64url"), "c2ln"].join(".");
const fill = (value: unknown): unknown => typeof value === "string" ? value.replaceAll("{email}", email)
  : Array.isArray(value) ? value.map(fill)
  : value !== null && typeof value === "object" ? ("$jwt" in value ? jwt(fill((value as {$jwt: unknown}).$jwt)) : Object.fromEntries(Object.entries(value).map(([key, entry]) => [key, fill(entry)])))
  : value;

type Case = (typeof fixture.cases)[number];
const ports = (row: Case): AccountPortsV1 & {origin: string} => {
  const commands = fill(row.commands) as Record<string, string>, files = fill(row.files) as Record<string, unknown>, sqlite = fill(row.sqlite) as Record<string, unknown[]>, lists = row.lists as Record<string, string[]>;
  return {
    origin: row.origin, platform: row.platform as "macos", nowMs: fixture.nowMs, environment: row.environment as unknown as Record<string, string>, salt: fixture.salt,
    run: async (command: string, args: readonly string[]) => commands[[command, ...args].join(" ")] ?? commands[command] ?? null,
    file: async (path: string) => files[path] === undefined ? null : JSON.stringify(files[path]),
    exists: (path: string) => row.exists.includes(path) || files[path] !== undefined,
    list: (directory: string) => lists[directory] ?? [],
    sqlite: async (path, name) => (sqlite[`${path}|${name}`] ?? null) as Record<string, unknown>[] | null
  };
};

for (const row of fixture.cases) {
  test(`the tool accounts of a ${row.name} machine are read from local signals as the fixture expects, match the schema and hold no email`, async () => {
    const record = await readAccountsV1(ports(row));
    expect(validate(record)).toBe(true);
    expect(record as unknown).toEqual({version: 1, origin: row.origin, platform: row.platform, tools: row.expected, atMs: fixture.nowMs});
    expect(record.tools.map(tool => tool.id)).toEqual(accountsCatalogV1.map(entry => entry.id));
    expect(JSON.stringify(record)).not.toMatch(ADDRESS);
    expect(JSON.stringify(record)).not.toMatch(/Fixture Worker|not-a-real-token|acc-1|user-1|github\|42/u);
  });

  test(`a live reveal on a ${row.name} machine answers the email only where the tool's own config holds a signed-in account`, async () => {
    for (const entry of accountsCatalogV1) {
      const answer = await revealAccountV1({...ports(row), id: entry.id});
      expect(validateReveal(answer)).toBe(true);
      expect(answer).toEqual({id: entry.id, email: fill((row.reveal as Record<string, string | null>)[entry.id]) as string | null});
    }
  });

  test(`the sign-in table of a ${row.name} machine names the step per tool in English and German`, async () => {
    const rows = fleetLoginsV1({[row.origin]: await readAccountsV1(ports(row))}, {nowMs: fixture.nowMs});
    for (const [state, ids] of Object.entries(row.logins)) expect(rows.filter(entry => entry.state === state).map(entry => entry.id as string)).toEqual(ids);
    for (const language of ["en", "de"] as const) {
      const table = fleetLoginsMarkdownV1(rows, language);
      expect(table).toContain(`semio-${row.origin}`);
      for (const entry of rows.filter(item => item.state === "login")) expect(table).toContain(entry.login[language]);
      expect(table).not.toMatch(ADDRESS);
    }
    expect(() => fleetLoginsMarkdownV1(rows, "fr" as "en")).toThrow();
  });
}

test("NEGATIVE: a record, a publish or a published file holding an address is refused, and redaction removes every address", async () => {
  const record = await readAccountsV1(ports(fixture.cases[0]!)), leaked = {...record, tools: record.tools.map((tool, index) => index === 0 ? {...tool, plan: email} : tool)};
  expect(validate(leaked)).toBe(false);
  expect(() => assertAccountsPrivateV1(leaked)).toThrow(/refused/u);
  let thrown = "";
  try {assertAccountsPrivateV1(leaked);} catch (error) {thrown = String((error as Error).message);}
  expect(thrown).not.toMatch(ADDRESS);
  const root = mkdtempSync(join(tmpdir(), "accounts-"));
  try {
    await expect(publishAccountsV1({storeRoot: root, accounts: leaked})).rejects.toThrow();
    mkdirSync(join(root, "v1", "origins", "g1-m09"), {recursive: true});
    writeFileSync(accountsPathV1(root, "g1-m09"), JSON.stringify({...record, origin: "g1-m09", note: email}));
    expect(await readFleetAccountsV1({storeRoot: root})).toEqual({});
  } finally {rmSync(root, {recursive: true, force: true});}
  expect(redactAccountsV1(`open ${email} and <${email}>`)).not.toMatch(ADDRESS);
});

test("NEGATIVE: a failed publishing round reports a redacted error, so the service log never carries an address", async () => {
  const failures: string[] = [], stop = new AbortController();
  await startAccountsPublisherV1({target: () => ({storeRoot: "/store", origin: "g1-m01"}), signal: stop.signal, salt: async () => "s",
    read: async () => {throw Error(`config of ${email} unreadable`);}, publish: async () => "", failed: error => failures.push(String((error as Error).message))});
  stop.abort();
  expect(failures).toHaveLength(1);
  expect(failures[0]).toContain("unreadable");
  expect(failures.join("\n")).not.toMatch(ADDRESS);
});

test("a record is published atomically, read back by origin, and the fleet salt is created once and kept", async () => {
  const root = mkdtempSync(join(tmpdir(), "accounts-"));
  try {
    const salt = await readAccountsSaltV1({storeRoot: root});
    expect(salt).toMatch(/^[a-f0-9]{64}$/u);
    expect(await readAccountsSaltV1({storeRoot: root})).toBe(salt);
    const record = await readAccountsV1({...ports(fixture.cases[0]!), salt: salt!});
    expect(record.tools.find(tool => tool.id === "claude-cli")!.fingerprint).not.toBe(fixture.cases[0]!.expected[1]!.fingerprint);
    const path = await publishAccountsV1({storeRoot: root, accounts: record});
    expect(path).toBe(join(root, "v1", "origins", "g1-m07", "accounts.json"));
    expect(JSON.parse(readFileSync(path, "utf8"))).toEqual(record);
    expect(readdirSync(join(root, "v1", "origins", "g1-m07")).filter(name => name.endsWith(".tmp"))).toEqual([]);
    expect(await readFleetAccountsV1({storeRoot: root})).toEqual({"g1-m07": record});
    expect(readFileSync(join(root, "v1", "fleet", "accounts-salt"), "utf8")).not.toMatch(ADDRESS);
  } finally {rmSync(root, {recursive: true, force: true});}
});

test("the publisher writes at start and every period and stops on abort", async () => {
  const written: string[] = [], stop = new AbortController();
  await startAccountsPublisherV1({target: () => ({storeRoot: "/store", origin: "g1-m02"}), signal: stop.signal, policy: {publishMs: 20, staleMs: 1, commandMs: 1, salt: "x"}, salt: async () => "s",
    read: async ({origin}) => ({origin}) as any, publish: async ({accounts}) => {written.push(accounts.origin); return "";}});
  await Bun.sleep(70);
  const count = written.length;
  expect(count).toBeGreaterThan(1);
  stop.abort();
  await Bun.sleep(50);
  expect(written.length).toBe(count);
});

test("an origin outside the fleet pattern is refused without echoing an address", async () => {
  await expect(readAccountsV1({...ports(fixture.cases[0]!), origin: email})).rejects.toThrow(/origin required: ‹redacted›/u);
});

test.skipIf(process.platform !== "darwin")("NEGATIVE: on this Mac the live record and every line the command prints hold no address and match the schema", () => {
  const script = join(import.meta.dir, "🟨️accounts.mjs");
  const out = execFileSync(process.execPath, [script, "show", "--origin", "g1-server"], {encoding: "utf8", timeout: 60000, stdio: ["ignore", "pipe", "pipe"], cwd: tmpdir(), env: {...process.env, SEMIO_WORKSPACE_ROOT: tmpdir()}});
  expect(ADDRESS.test(out)).toBe(false);
  const record = JSON.parse(out);
  expect(validate(record)).toBe(true);
  expect(record.tools.every((tool: {fingerprint: string | null}) => tool.fingerprint === null)).toBe(true);
});
