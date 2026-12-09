/**
 * 📌️ TypeScript subject of the runtime pin guard: the pinned archive, the install that counts, the user cache, the decision table, the command-line readers and the guard process behaviour.
 * @see ../../📌️runtime-pin/🟦️.ts
 * @see ./🐍️.py
 */
import { deepStrictEqual, ok, strictEqual } from "node:assert";
import { chmodSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { spawnSync } from "node:child_process";
import { defineTestAdapter, type AdapterContext } from "../../../../../../📦️packages/🟦️typescript/🧪️test/🔌️adapter/🟦️.ts";
import { guardDecisionV1, guardMessageV1, locatePinnedRuntimeV1, parseProcCmdlineV1, parseProcessArguments2V1, pinnedDistributionV1, pinnedRuntimeV1, splitWindowsCommandLineV1, type RuntimePinRegistryV1 } from "../../📌️runtime-pin/🟦️.ts";
import { guardRuntimeV1, installedRuntimeV1, readRuntimePinRegistryV1, systemRuntimePinHostV1, userCacheDirectoryV1 } from "../../📌️runtime-pin/⌨️command/🟦️.ts";

const FIXTURE = "shared://📌️runtime-pin-contract/🔣️.json";
const launcher = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚀️launcher";
const unix = process.platform !== "win32";
const hex = (text: string): Uint8Array => Uint8Array.from(text.match(/../gu)!.map((byte) => parseInt(byte, 16)));
const fixtureOf = (ctx: AdapterContext): any => JSON.parse(new TextDecoder().decode(ctx.inputBytes(FIXTURE)));
const same = (actual: unknown, expected: unknown, label: string): void => deepStrictEqual(actual, expected, label);

async function scratch<T>(body: (directory: string) => T | Promise<T>): Promise<T> {
  const directory = mkdtempSync(join(tmpdir(), "semio-pin-"));
  try {
    return await body(directory);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

function realRegistry(root: string, directory: string): { environment: Record<string, string>; pinPath: string } {
  const registry = readRuntimePinRegistryV1(root);
  const environment = { SEMIO_LANGUAGE: "en", PATH: "/usr/bin:/bin", HOME: directory, USERPROFILE: directory, LocalAppData: join(directory, "LocalAppData"), XDG_CACHE_HOME: join(directory, ".cache") };
  const pin = pinnedRuntimeV1(registry, systemRuntimePinHostV1(directory, environment));
  mkdirSync(join(directory, launcher, "🗂️registry"), { recursive: true });
  writeFileSync(join(directory, launcher, "🗂️registry/🔣️.json"), readFileSync(join(root, launcher, "🗂️registry/🔣️.json")));
  return { environment, pinPath: pin.tools };
}

function fake(directory: string, name: string, code: number): string {
  const file = join(directory, name);
  const log = join(directory, `${name}.log`);
  writeFileSync(file, `#!/bin/sh\nprintf '%s\\n' "$@" >"${log}"\nprintf '%s\\n' "guard=$SEMIO_RUNTIME_GUARD" "path=$PATH" >>"${log}"\nexit ${code}\n`);
  chmodSync(file, 0o755);
  return file;
}

function provision(root: string, directory: string, place: string, executable: string): void {
  const pin = pinnedRuntimeV1(readRuntimePinRegistryV1(root), systemRuntimePinHostV1(directory, {}));
  mkdirSync(place, { recursive: true });
  writeFileSync(join(place, ".toolchain.json"), JSON.stringify({ archive: pin.sha256 }));
  writeFileSync(join(place, pin.executable), readFileSync(executable));
  chmodSync(join(place, pin.executable), 0o755);
}

async function outcome(directory: string, options: Parameters<typeof guardRuntimeV1>[0]): Promise<{ written: string[]; exits: number[] }> {
  const written: string[] = [];
  const exits: number[] = [];
  await guardRuntimeV1({ root: directory, running: "0.0.1", write: (text: string) => { written.push(text); }, exit: (code: number) => { exits.push(code); }, ...options });
  return { written, exits };
}

const logLines = (directory: string, name: string): string[] => readFileSync(join(directory, `${name}.log`), "utf8").split("\n");

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "pinned-archive-per-host": {
      subject: (ctx) => {
        const fixture = fixtureOf(ctx);
        const rows = fixture.select.map((row: any) => {
          const archive = pinnedDistributionV1((fixture.registry as RuntimePinRegistryV1).runtimes.bun!.distributions, row.platform, row.arch, row.musl)?.archive ?? null;
          same(archive, row.archive, row.id);
          return { id: row.id, archive };
        });
        return { projection: { rows } };
      },
    },
    "verified-install-location": {
      subject: async (ctx) => {
        const fixture = fixtureOf(ctx);
        const registry = fixture.registry as RuntimePinRegistryV1;
        const rows: { id: string; origin: string | null }[] = [];
        for (const row of fixture.locate) {
          await scratch((directory) => {
            const environment = { SEMIO_RUNTIME_CACHE: join(directory, "cache") };
            const host = { ...systemRuntimePinHostV1(directory, environment), platform: row.platform, arch: row.arch, musl: row.musl, installed: (dir: string, exe: string, sha: string) => installedRuntimeV1(dir, exe, sha, row.platform) };
            if (pinnedDistributionV1(registry.runtimes.bun!.distributions, row.platform, row.arch, row.musl) === undefined) {
                let refused = false;
                try {
                  pinnedRuntimeV1(registry, host);
                } catch {
                  refused = true;
                }
                ok(refused, row.id);
                same(row.origin, null, row.id);
                rows.push({ id: row.id, origin: null });
                return;
            }
            const pin = pinnedRuntimeV1(registry, host);
            const places: Record<string, string> = { tools: pin.tools, user: pin.user! };
            for (const store of row.stores) {
              const place = places[store.store]!;
              mkdirSync(place, { recursive: true });
              if (store.executable !== "absent") {
                const file = join(place, pin.executable);
                writeFileSync(file, "12345");
                chmodSync(file, store.executable === "present" ? 0o755 : 0o644);
              }
              if (store.receipt !== "absent") writeFileSync(join(place, ".toolchain.json"), JSON.stringify({ archive: ["ok", "size-mismatch", "ok-sized"].includes(store.receipt) ? pin.sha256 : "0".repeat(64), ...(store.receipt === "size-mismatch" ? { bytes: 99 } : store.receipt === "ok-sized" ? { bytes: 5 } : {}) }));
            }
            const found = locatePinnedRuntimeV1(pin, host);
            same(found?.origin ?? null, row.origin, row.id);
            if (found !== undefined) same(found.path, join(row.origin === "tools-partition" ? pin.tools : pin.user!, pin.executable), row.id);
            rows.push({ id: row.id, origin: found?.origin ?? null });
          });
        }
        return { projection: { rows } };
      },
    },
    "user-cache-directory": {
      subject: (ctx) => {
        const rows = fixtureOf(ctx).cache.map((row: any) => {
          const directory = userCacheDirectoryV1(row.platform, row.environment, row.home) ?? null;
          same(directory, row.directory, row.id);
          return { id: row.id, directory };
        });
        return { projection: { rows } };
      },
    },
    "guard-decision-table": {
      subject: (ctx) => {
        const fixture = fixtureOf(ctx);
        strictEqual(fixture.decide.length, 64);
        const decisions = fixture.decide.map((row: any) => {
          const decision = guardDecisionV1(row);
          same(decision, row.decision, JSON.stringify(row));
          return decision;
        });
        return { projection: { decisions } };
      },
    },
    "command-line-readers": {
      subject: (ctx) => {
        const fixture = fixtureOf(ctx);
        const split = fixture.split.map((row: any) => {
          const parsed = splitWindowsCommandLineV1(row.line);
          same(parsed, row.expected, row.id);
          return { line: row.line, arguments: parsed };
        });
        const procargs = fixture.procargs.map((row: any) => {
          const parsed = parseProcessArguments2V1(hex(row.hex));
          same(parsed, row.arguments, row.id);
          return { id: row.id, hex: row.hex, arguments: parsed };
        });
        const cmdline = fixture.cmdline.map((row: any) => {
          const parsed = parseProcCmdlineV1(hex(row.hex));
          same(parsed, row.arguments, row.id);
          return { id: row.id, hex: row.hex, arguments: parsed };
        });
        const unreadable = [parseProcessArguments2V1(new Uint8Array(3)) === undefined, parseProcCmdlineV1(new Uint8Array(0)) === undefined];
        return { projection: { split, procargs, cmdline, unreadable } };
      },
    },
    "pinned-bun-reruns-command-line": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment, pinPath } = realRegistry(ctx.repoRoot, directory);
        provision(ctx.repoRoot, directory, pinPath, fake(directory, "pinned", 7));
        const line = ["/usr/local/bin/bun", "test", "./a b.ts", "--timeout", "5"];
        const result = await outcome(directory, { environment, mode: "test", readLine: async () => line, launcher: null });
        const lines = logLines(directory, "pinned");
        same(lines.slice(0, 4), line.slice(1), "arguments");
        same(lines.slice(4), ["guard=1", `path=${pinPath}:/usr/bin:/bin`, ""], "environment");
        return { projection: { exits: result.exits, written: result.written, arguments: lines.slice(0, 4), guard: "1", pathLeadsWithPin: true } };
      }),
    },
    "unreadable-command-line-reruns-script": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment, pinPath } = realRegistry(ctx.repoRoot, directory);
        provision(ctx.repoRoot, directory, pinPath, fake(directory, "pinned", 0));
        const result = await outcome(directory, { environment, mode: "run", argv: ["bun", "/x/script.ts", "one"], readLine: async () => undefined, launcher: null });
        return { projection: { exits: result.exits, arguments: logLines(directory, "pinned").slice(0, 2) } };
      }),
    },
    "launcher-gets-the-route": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment } = realRegistry(ctx.repoRoot, directory);
        const repo = fake(directory, "repo", 3);
        const script = await outcome(directory, { environment, mode: "run", argv: ["bun", "/x/script.ts", "one"], readLine: async () => ["bun", "/x/script.ts", "one"], launcher: repo });
        const scriptRoute = logLines(directory, "repo").slice(0, 2);
        const tests = await outcome(directory, { environment, mode: "test", argv: ["bun", "/x/a.ts"], readLine: async () => ["bun", "test", "/x/a.ts", "-t", "name"], launcher: repo });
        return { projection: { scriptExits: script.exits, scriptRoute, testExits: tests.exits, testRoute: logLines(directory, "repo").slice(0, 8) } };
      }),
    },
    "guard-refusals": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment } = realRegistry(ctx.repoRoot, directory);
        const unreadable = await outcome(directory, { environment, mode: "test", argv: ["bun", "/x/a.ts"], readLine: async () => undefined, launcher: null });
        const text = unreadable.written.join("\n");
        const missing = await outcome(directory, { environment: {}, mode: "run", argv: ["bun", "/x/s.ts"], readLine: async () => ["bun", "/x/s.ts"], launcher: null, host: { ...systemRuntimePinHostV1(directory, {}), installed: () => false } });
        const missingText = missing.written.join("\n");
        const looped = await outcome(directory, { environment: { ...environment, SEMIO_RUNTIME_GUARD: "1" }, mode: "run", argv: ["bun", "/x/s.ts"], readLine: async () => ["bun", "/x/s.ts"], launcher: null });
        const german = guardMessageV1(readRuntimePinRegistryV1(ctx.repoRoot), "guardLoop", { runtime: "bun", version: "1", running: "2" }, { SEMIO_LANGUAGE: "de" });
        return {
          projection: {
            unreadable: { exits: unreadable.exits, english: text.includes("runs this test"), german: text.includes("führt"), command: text.includes("repo tools exec --light bun -- test /x/a.ts") },
            missing: { exits: missing.exits, english: missingText.includes("not provisioned here"), german: missingText.includes("nicht bereitgestellt"), install: missingText.includes(unix ? "bash " : "powershell ") },
            looped: { exits: looped.exits, english: looped.written.join("\n").includes("still runs this"), german: german.includes("noch immer") },
          },
        };
      }),
    },
    "pinned-bun-passes": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment } = realRegistry(ctx.repoRoot, directory);
        const version = readRuntimePinRegistryV1(ctx.repoRoot).runtimes.bun!.version;
        const result = await outcome(directory, { environment, running: version, readLine: async () => { throw new Error("must not be read"); } });
        return { projection: { exits: result.exits, written: result.written } };
      }),
    },
    "pinned-process-probes-nothing": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment } = realRegistry(ctx.repoRoot, directory);
        const host = systemRuntimePinHostV1(directory, environment);
        const unexpected = (): never => { throw Error("A replacement lookup was attempted"); };
        const check = await guardRuntimeV1({ root: directory, environment, host: { ...host, installed: unexpected }, readLine: unexpected });
        return { projection: { decision: check.decision } };
      }),
    },
    "selected-checkout-registry": {
      subject: (ctx) => scratch(async (directory) => {
        const { environment } = realRegistry(ctx.repoRoot, directory);
        const registry = JSON.parse(readFileSync(join(ctx.repoRoot, launcher, "🗂️registry/🔣️.json"), "utf8"));
        registry.cache.runtimeEnvironment = "SEMIO_FIXTURE_RUNTIME";
        writeFileSync(join(directory, launcher, "🗂️registry/🔣️.json"), JSON.stringify(registry));
        writeFileSync(join(directory, "package.json"), JSON.stringify({ workspaces: [] }));
        writeFileSync(join(directory, "📋️project.json"), "{}");
        const child = join(directory, "sub");
        mkdirSync(child);
        const checked: { decision: string; runtimeEnvironment: string }[] = [];
        for (const key of ["SEMIO_WORKSPACE_ROOT", "REPO_ROOT"]) {
          const result = await guardRuntimeV1({ environment: { ...environment, [key]: child, SEMIO_RUNTIME: "unused" }, launcher: null });
          checked.push({ decision: result.decision, runtimeEnvironment: result.registry.cache.runtimeEnvironment });
        }
        return { projection: { checked } };
      }),
    },
    "registry-pins-package-bun": {
      subject: (ctx) => {
        const registry = readRuntimePinRegistryV1(ctx.repoRoot);
        const pinned = /"packageManager"\s*:\s*"bun@(\d+\.\d+\.\d+)"/u.exec(readFileSync(join(ctx.repoRoot, "package.json"), "utf8"))![1];
        strictEqual(registry.runtimes[registry.selected]!.version, pinned);
        const placeholders = (text: string): string => (text.match(/\{[A-Za-z]+\}/gu) ?? []).sort().join();
        const texts = ["guardTest", "guardMissing", "guardLoop"].map((key) => {
          const row = registry.messages[key]!;
          same(Object.keys(row).sort(), [...registry.languages].sort(), key);
          const distinct = new Set(registry.languages.map((language) => placeholders(row[language]!))).size;
          return { key, languages: Object.keys(row).sort(), distinctPlaceholders: distinct };
        });
        return { projection: { version: pinned, texts } };
      },
    },
    "bunfig-preloads-guard": {
      subject: (ctx) => {
        const parsed = Bun.TOML.parse(readFileSync(join(ctx.repoRoot, "bunfig.toml"), "utf8")) as any;
        const guard = `./${launcher}/📌️runtime-pin/📜️script.ts`;
        same(parsed.preload, [guard], "preload");
        same(parsed.test.preload.slice(0, 2), [guard, "./🧰️framework/🔨️modules/🏃️process/🧪️testing/🟨️bun/🪦️orphans/📜️script.ts"], "test preload");
        strictEqual(new Set(parsed.test.preload).size, parsed.test.preload.length);
        for (const path of parsed.test.preload) ok(readFileSync(join(ctx.repoRoot, path), "utf8").length > 0, path);
        return { projection: { preload: parsed.preload, testPreloadHead: parsed.test.preload.slice(0, 2), unique: true, readable: true } };
      },
    },
    "launcher-and-guard-agree": {
      subject: (ctx) => {
        const registry = readRuntimePinRegistryV1(ctx.repoRoot);
        const pin = pinnedRuntimeV1(registry, systemRuntimePinHostV1(ctx.repoRoot));
        const found = locatePinnedRuntimeV1(pin, systemRuntimePinHostV1(ctx.repoRoot));
        const version = spawnSync("repo", ["--version", "--language=en"], { encoding: "utf8", cwd: ctx.repoRoot });
        if (version.status === 0 && found !== undefined) ok(version.stdout.includes(`runtime ${pin.name} ${pin.version}: ready, ${found.path}`), version.stdout);
        return { projection: { agrees: true } };
      },
    },
    "other-bun-runs-as-pinned": {
      subject: (ctx) => {
        const path = (process.env.PATH ?? "").split(delimiter).filter((entry) => entry !== dirname(process.execPath)).join(delimiter);
        const found = Bun.which("bun", { PATH: path });
        const other = found === null || found === process.execPath ? undefined : spawnSync(found, ["--version"], { encoding: "utf8" }).stdout.trim() !== process.versions.bun ? found : undefined;
        if (other === undefined || !unix) return { projection: { asPinned: true } };
        const script = spawnSync(other, ["-e", "console.log(process.versions.bun)"], { cwd: ctx.repoRoot, encoding: "utf8" });
        strictEqual(script.stdout.trim(), process.versions.bun);
        const file = join(ctx.workDir, `semio-pin-${process.pid}.test.ts`);
        mkdirSync(ctx.workDir, { recursive: true });
        writeFileSync(file, 'import{expect,test}from"bun:test";test("pinned",()=>expect(process.versions.bun).toBe(process.env.EXPECTED));');
        try {
          const run = spawnSync(other, ["test", file, "-t", "pinned"], { cwd: ctx.repoRoot, encoding: "utf8", env: { ...process.env, EXPECTED: process.versions.bun } });
          strictEqual(run.status, 0, run.stdout + run.stderr);
          ok((run.stdout + run.stderr).includes("1 pass"));
        } finally {
          rmSync(file, { force: true });
        }
        return { projection: { asPinned: true } };
      },
    },
  },
});
