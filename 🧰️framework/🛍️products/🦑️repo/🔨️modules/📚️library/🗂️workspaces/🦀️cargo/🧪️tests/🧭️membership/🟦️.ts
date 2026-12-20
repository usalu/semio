import { registeredToolExecutableV1 } from "../../../../../../../../🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import TOML from "@iarna/toml";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { discoverCargoWorkspaces, cargoMembershipFindingsV1, healCargoMembershipV1, publishCargoWorkspaceMemberships, type CargoWorkspaceScope } from "../../🟦️.ts";
import { cargoMembershipReportV1 } from "../../🧭️membership/🟦️.ts";

const owner = resolve(import.meta.dir, "../.."), fixture = JSON.parse(readFileSync(join(owner, "🧪️tests/🧫️fixtures/🧭️membership/🔣️.json"), "utf8")) as { schemaVersion: number; cases: { name: string; files: Record<string, string>; findings: unknown[]; healable: boolean; healedMembers: string[] | null }[] };
const artifactRoot = process.env.SEMIO_TEST_ARTIFACT_DIR;
if (!artifactRoot) throw Error("SEMIO_TEST_ARTIFACT_DIR is required");
const validate = new Ajv({ strict: true }).compile(JSON.parse(readFileSync(join(owner, "🧭️membership/🧬️schema/🔣️.json"), "utf8")));
const build = (name: string, files: Record<string, string>): string => {
  mkdirSync(artifactRoot, { recursive: true });
  const root = mkdtempSync(join(artifactRoot, `membership-${name}-`));
  for (const [path, text] of Object.entries(files)) { mkdirSync(dirname(join(root, path)), { recursive: true }); writeFileSync(join(root, path), text); }
  return root;
};
const control = { signal: new AbortController().signal } as never;
const invocation = (root: string): readonly string[] => ["build", "--manifest-path", join(root, "Cargo.toml")];
const native = (root: string) => Bun.spawnSync([registeredToolExecutableV1("cargo"), "metadata", "--offline", "--no-deps", "--format-version", "1", "--manifest-path", join(root, "Cargo.toml")], { cwd: root, stdout: "pipe", stderr: "pipe" });

test("the membership fixture is language-neutral and every finding it names satisfies the schema", () => {
  expect(fixture.schemaVersion).toBe(1);
  for (const row of fixture.cases) expect(validate(row.findings), row.name).toBe(true);
});

for (const row of fixture.cases) test(`membership findings and regeneration: ${row.name}`, async () => {
  const root = build(row.name, row.files), owners: readonly CargoWorkspaceScope[] = discoverCargoWorkspaces(root);
  const report = cargoMembershipReportV1(cargoMembershipFindingsV1(root, owners));
  expect(validate(report.findings), JSON.stringify(validate.errors)).toBe(true);
  expect(report.findings).toEqual(cargoMembershipReportV1(row.findings as never).findings);
  const locks: string[] = [];
  const ports = { lock: async (scope: CargoWorkspaceScope) => { locks.push(scope.manifest); }, report: () => {} };
  if (!row.healable) {
    await expect(healCargoMembershipV1(root, invocation(root), root, {}, control, ports)).rejects.toThrow();
    expect(locks).toEqual([]);
    return;
  }
  const healed = await healCargoMembershipV1(root, invocation(root), root, {}, control, ports);
  expect(healed.length).toBe(row.findings.length);
  expect(locks).toEqual(row.findings.length ? ["Cargo.toml"] : []);
  expect(cargoMembershipFindingsV1(root)).toEqual([]);
  const source = readFileSync(join(root, "Cargo.toml"), "utf8"), document = Bun.TOML.parse(source) as { workspace: { members: string[]; exclude: string[] } };
  expect(document).toEqual(TOML.parse(source) as never);
  expect(document.workspace.members).toEqual(row.healedMembers!);
  expect(document.workspace.exclude).toEqual(["standalone"]);
  const metadata = native(root);
  expect(metadata.exitCode, metadata.stderr.toString()).toBe(0);
  expect(JSON.parse(metadata.stdout.toString()).workspace_members.length).toBe(row.healedMembers!.length);
  expect(publishCargoWorkspaceMemberships(root, "check").every(entry => !entry.changed)).toBe(true);
  expect(await healCargoMembershipV1(root, invocation(root), root, {}, control, ports)).toEqual([]);
});

test("regeneration is deterministic and a second pass changes nothing", async () => {
  const row = fixture.cases.find(entry => entry.name === "order")!, root = build("deterministic", row.files);
  await healCargoMembershipV1(root, invocation(root), root, {}, control, { lock: async () => {}, report: () => {} });
  const first = readFileSync(join(root, "Cargo.toml"), "utf8");
  publishCargoWorkspaceMemberships(root, "write");
  expect(readFileSync(join(root, "Cargo.toml"), "utf8")).toBe(first);
});

test("manifest queries and lock-only invocations never heal", async () => {
  const row = fixture.cases.find(entry => entry.name === "missing")!, root = build("query", row.files), before = readFileSync(join(root, "Cargo.toml"), "utf8");
  expect(await healCargoMembershipV1(root, ["metadata", "--no-deps", "--manifest-path", join(root, "Cargo.toml")], root, {}, control, { lock: async () => {} })).toEqual([]);
  expect(readFileSync(join(root, "Cargo.toml"), "utf8")).toBe(before);
});

test("authored exclusions still naming a manifest are kept and vanished ones are pruned", () => {
  const row = fixture.cases.find(entry => entry.name === "clean")!, root = build("exclusions", { ...row.files, "kept/path/Cargo.toml": '[package]\nname="kept"\nversion="0.1.0"\nedition="2021"\n', "Cargo.toml": row.files["Cargo.toml"]!.replace('exclude=["standalone"]', 'exclude=["standalone","kept/path","gone/path"]') });
  expect(cargoMembershipFindingsV1(root)).toEqual([]);
  publishCargoWorkspaceMemberships(root, "write");
  expect((Bun.TOML.parse(readFileSync(join(root, "Cargo.toml"), "utf8")) as { workspace: { exclude: string[] } }).workspace.exclude).toEqual(["kept/path", "standalone"]);
});

test("repeated entries left by a merge are dropped before discovery and the owner is healed in the same step", async () => {
  const row = fixture.cases.find(entry => entry.name === "missing")!, root = build("repeated", { ...row.files, "Cargo.toml": row.files["Cargo.toml"]!.replace('members=["crates/a"]', 'members=["crates/a","crates/a"]') });
  expect(() => discoverCargoWorkspaces(root)).toThrow();
  const healed = await healCargoMembershipV1(root, invocation(root), root, {}, control, { lock: async () => {}, report: () => {} });
  expect(healed).toEqual([{ kind: "missing", workspace: ".", member: "crates/b" }]);
  expect((Bun.TOML.parse(readFileSync(join(root, "Cargo.toml"), "utf8")) as { workspace: { members: string[] } }).workspace.members).toEqual(["crates/a", "crates/b"]);
});


test("an explicit manifest heals only its selected owner for a named package", async () => {
  const row = fixture.cases.find(entry => entry.name === "clean")!;
  const nested = row.files["standalone/Cargo.toml"]!.replace('members=["lone"]', 'members=["lone","vanished"]');
  const root = build("explicit-owner", { ...row.files, "standalone/Cargo.toml": nested });
  const args = ["build", "--manifest-path", join(root, "Cargo.toml"), "-p", "a"];
  const metadata = native(root);
  expect(metadata.exitCode, metadata.stderr.toString()).toBe(0);
  expect(JSON.parse(metadata.stdout.toString()).packages.map((pkg: { name: string }) => pkg.name)).toContain("a");
  expect(await healCargoMembershipV1(root, args, root, {}, control, { lock: async () => {}, report: () => {} })).toEqual([]);
  expect(readFileSync(join(root, "standalone/Cargo.toml"), "utf8")).toBe(nested);
});

test("healing another owner does not refresh its independent lock for this invocation", async () => {
  const row = fixture.cases.find(entry => entry.name === "clean")!;
  const nested = row.files["standalone/Cargo.toml"]!.replace('members=["lone"]', 'members=["lone","vanished"]');
  const root = build("nested-lock", { ...row.files, "standalone/Cargo.toml": nested }), locks: string[] = [];
  const healed = await healCargoMembershipV1(root, ["build", "-p", "a"], root, {}, control, { lock: async owner => { locks.push(owner.manifest); }, report: () => {} });
  expect(healed.some(finding => finding.workspace === "standalone")).toBe(true);
  expect(locks).toEqual([]);
});
