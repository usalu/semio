import {expect, test} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import {execFileSync} from "node:child_process";
import {existsSync, lstatSync, mkdirSync, mkdtempSync, readFileSync, readlinkSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {accountsCatalogV1} from "../🟨️accounts.mjs";
import {assistantDistributionV1, assistantPinsV1, downloadPinnedV1, prepareAssistantV1, verifyAssistantV1} from "./🟨️.mjs";
import fixture from "./🧪️install.json";
import schema from "./🧬️schema/🔣️.json";
import registry from "../../../📚️library/🏗️build/🧰️tool-setup/🔣️.json";
import scope from "../../../📚️library/🏗️build/🧰️tool-setup/🎯️role-scope/🧬️schema/🔣️.json";

const os = {darwin: "macos", win32: "windows", linux: "linux"} as const;
const sha256 = (file: string) => execFileSync("shasum", ["-a", "256", file], {encoding: "utf8"}).split(" ")[0]!;
const serve = (files: Record<string, Uint8Array>) => Bun.serve({port: 0, fetch: request => {const body = files[new URL(request.url).pathname]; return body === undefined ? new Response("missing", {status: 404}) : new Response(new Uint8Array(body));}});

test("the pins match their schema, name every tool of the record and only hosts the tool exists for", () => {
  expect(new Ajv2020({allErrors: true}).compile(schema)(assistantPinsV1)).toBe(true);
  expect(Object.keys(assistantPinsV1.tools)).toEqual(accountsCatalogV1.map(row => row.id));
  for (const row of accountsCatalogV1) for (const host of Object.keys(assistantPinsV1.tools[row.id].hosts)) expect(row.platforms).toContain(os[host.split("-")[0] as keyof typeof os]);
  for (const host of fixture.fleetHosts) for (const row of accountsCatalogV1) if (row.platforms.includes(os[host.split("-")[0] as keyof typeof os])) expect(assistantDistributionV1(row.id, host)).toBeDefined();
  expect(JSON.stringify(assistantPinsV1)).not.toMatch(/[^\s@"]+@[^\s@"]+/u);
});

test("the tool table sets up every assistant through this script on the declared platforms, in the assistants group of every role", () => {
  const rows = registry.tools.filter(row => row.id in fixture.registryPlatforms);
  expect(rows.map(row => row.id)).toEqual(Object.keys(fixture.registryPlatforms));
  for (const row of rows) {
    expect(row.platforms ?? ["darwin", "linux", "win32"]).toEqual((fixture.registryPlatforms as Record<string, string[]>)[row.id]!);
    expect(row.setup).toEqual({kind: "script", script: "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🤖️assistants/🟨️.mjs", prepare: ["prepare", row.id], verify: ["verify", row.id]});
    expect(row.pin).toEqual({format: "json", file: "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🤖️assistants/🔣️.json", pointer: `/tools/${row.id}/version`});
    expect(registry.groups.all).toContain(row.id);
  }
  const policy = scope.definitions.Policy.const;
  expect(policy.groups.assistants).toEqual(Object.keys(fixture.registryPlatforms));
  for (const role of Object.values(policy.roles)) expect(role).toContain("assistants");
});

for (const row of fixture.verify) {
  test(`verify: ${row.name} answers ${row.exit}`, async () => {
    const lines: string[] = [], where = row.distribution === "download" ? {host: "darwin-arm64"} : row.distribution === "manual" ? {distribution: assistantDistributionV1("codex-app", "win32-x64")} : {host: "linux-arm64"};
    expect(await verifyAssistantV1("codex-cli", {detect: async () => ({id: "codex-cli", ...row.found}), ...where, say: line => lines.push(line)})).toBe(row.exit as 0 | 1);
    expect(lines).toHaveLength(1);
    expect(lines[0]).toMatch(/^\[assistants\] .+ \/ .+$/u);
    if (row.notice === "manual") expect(lines[0]).toContain("Microsoft Store");
  });
}

test("a download is accepted only with the pinned size and sha256, the same digest shasum computes", async () => {
  const work = mkdtempSync(join(tmpdir(), "assistants-")), body = new TextEncoder().encode("pinned payload ".repeat(1000)), server = serve({"/a.bin": body});
  try {
    const reference = join(work, "reference");
    writeFileSync(reference, body);
    const pin = {url: `http://localhost:${server.port}/a.bin`, sha256: sha256(reference), bytes: body.length}, seen: number[] = [];
    expect(await downloadPinnedV1(pin, join(work, "ok"), {progress: percent => seen.push(percent)})).toBe(join(work, "ok"));
    expect(seen.at(-1)).toBe(100);
    await expect(downloadPinnedV1({...pin, sha256: "0".repeat(64)}, join(work, "bad"))).rejects.toThrow(/sha256/u);
    expect(existsSync(join(work, "bad"))).toBe(false);
    await expect(downloadPinnedV1({...pin, bytes: pin.bytes + 1}, join(work, "short"))).rejects.toThrow();
    await expect(downloadPinnedV1({...pin, url: `http://localhost:${server.port}/none`}, join(work, "none"))).rejects.toThrow(/404/u);
  } finally {server.stop(true); rmSync(work, {recursive: true, force: true});}
});

test.skipIf(process.platform === "win32")("a missing binary member and a missing package are installed per user under the home, verified by detection, and the work folder is removed", async () => {
  const home = mkdtempSync(join(tmpdir(), "assistants-home-")), source = mkdtempSync(join(tmpdir(), "assistants-src-"));
  try {
    mkdirSync(join(source, "pkg", "dist-package"), {recursive: true});
    writeFileSync(join(source, "codex-test"), "#!/bin/sh\necho codex-cli 9.9.9\n");
    writeFileSync(join(source, "pkg", "dist-package", "cursor-agent"), "#!/bin/sh\necho 2099.1.1-abc\n");
    execFileSync("tar", ["-czf", join(source, "binary.tar.gz"), "-C", source, "codex-test"]);
    execFileSync("tar", ["-czf", join(source, "package.tar.gz"), "-C", join(source, "pkg"), "dist-package"]);
    const server = serve({"/binary.tar.gz": readFileSync(join(source, "binary.tar.gz")), "/package.tar.gz": readFileSync(join(source, "package.tar.gz"))});
    try {
      const pin = (name: string, install: object) => ({url: `http://localhost:${server.port}/${name}`, sha256: sha256(join(source, name)), bytes: readFileSync(join(source, name)).length, install}) as any;
      const environment = {HOME: home}, lines: string[] = [];
      const detect = (path: string) => async ({id}: {id: string}) => ({id, supported: true, installed: existsSync(path), version: existsSync(path) ? "9.9.9" : null}) as any;
      const binary = join(home, ".local", "bin", "codex");
      expect(await prepareAssistantV1("codex-cli", {environment, detect: detect(binary), say: line => lines.push(line), distribution: pin("binary.tar.gz", {kind: "binary", format: "tar.gz", member: "codex-test", name: "codex"})})).toBe(binary);
      expect(execFileSync(binary, [], {encoding: "utf8"}).trim()).toBe("codex-cli 9.9.9");
      const link = join(home, ".local", "bin", "cursor-agent");
      expect(await prepareAssistantV1("cursor-cli", {environment, detect: detect(link), version: "2099.1.1-abc", say: line => lines.push(line), distribution: pin("package.tar.gz", {kind: "package", format: "tar.gz", strip: 1, home: "cursor-agent", entry: "cursor-agent", name: "cursor-agent"})})).toBe(join(home, ".local", "share", "cursor-agent", "2099.1.1-abc", "cursor-agent"));
      expect(lstatSync(link).isSymbolicLink()).toBe(true);
      expect(readlinkSync(link)).toBe(join(home, ".local", "share", "cursor-agent", "2099.1.1-abc", "cursor-agent"));
      expect(execFileSync(link, [], {encoding: "utf8"}).trim()).toBe("2099.1.1-abc");
      expect(await prepareAssistantV1("codex-cli", {environment, detect: detect(binary), say: line => lines.push(line)})).toBeNull();
      expect(execFileSync("ls", ["-A", join(home, ".cache", "semio", "assistants")], {encoding: "utf8"}).trim()).toBe("");
      expect(lines.some(line => line.includes("100 %"))).toBe(true);
      await expect(prepareAssistantV1("codex-cli", {environment, detect: async ({id}) => ({id, supported: true, installed: false, version: null}) as any, say: () => {}, distribution: pin("binary.tar.gz", {kind: "binary", format: "tar.gz", member: "codex-test", name: "codex"})})).rejects.toThrow(/still missing/u);
    } finally {server.stop(true);}
  } finally {rmSync(home, {recursive: true, force: true}); rmSync(source, {recursive: true, force: true});}
});
