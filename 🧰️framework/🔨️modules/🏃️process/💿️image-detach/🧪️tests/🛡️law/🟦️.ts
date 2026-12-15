/** 🛡️ Law: no source file outside the detach port detaches, ejects or unmounts a disk image or volume itself, and only the module that owns a protected volume may issue its owner capability. The pure `imageDetachLawViolationV1` is checked on small texts, the tree on every file `git grep` finds. */
import { expect, test } from "bun:test";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import schema from "../../🧬️schema/🔣️.json" with { type: "json" };

const law = schema.definitions.Law.const, guarded = schema.definitions.Protected.const;
const tools = new RegExp(law.tools, "iu"), calls = law.calls.map(row => new RegExp(row, "u")), shell = new RegExp(law.shellCalls, "u"), testCalls = new RegExp(law.testCalls, "su");
const root = (() => { let at = import.meta.dirname; while (at !== dirname(at)) { if (spawnSync("test", ["-f", join(at, "Cargo.lock")]).status === 0) return at; at = dirname(at); } throw new Error("repository root not found"); })();

const withoutComments = (text: string) => text.replace(/\/\*[\s\S]*?\*\//gu, "").split("\n").filter(line => !/^\s*(\/\/|#|\*|\/\/\/|\/\/!)/u.test(line)).join("\n");

/** 🔎️ Says why a file is a direct caller of the disk image tools, or `undefined`: it names a tool, spells a detach, eject or unmount call and Pure. */
export function imageDetachLawViolationV1(path: string, text: string): string | undefined {
  if (law.excluded.some(part => path.includes(part)) || !law.extensions.includes(path.split(".").pop() ?? "")) return undefined;
  const code = withoutComments(text);
  if (!tools.test(code)) return undefined;
  if (path.includes(law.testPath)) return testCalls.test(code) ? path + " spawns " + law.testCalls : undefined;
  const hit = [...calls, ...path.endsWith(".sh") ? [shell] : []].find(row => row.test(code));
  return hit === undefined ? undefined : path + " calls " + hit.source;
}

test("the law reads a direct call and lets the port, fakes and comments through", () => {
  const spawned = "import {spawnSync} from 'node:child_process';spawnSync('/usr/bin/hdiutil',['detach','/x']);";
  expect(imageDetachLawViolationV1("a/🟦️.ts", spawned)).toContain("calls");
  expect(imageDetachLawViolationV1("a/🦀️.rs", 'Command::new("/usr/bin/hdiutil").args(["detach", m])')).toContain("calls");
  expect(imageDetachLawViolationV1("a/🟨️.mjs", "const run=(p,a)=>spawnSync(p,a);run('diskutil',['eject',mount]);")).toContain("calls");
  expect(imageDetachLawViolationV1("a/🟦️.ts", "run(program,detachArguments)+hdiutil")).toContain("calls");
  expect(imageDetachLawViolationV1("a/b.sh", "hdiutil detach /x")).toContain("calls");
  expect(imageDetachLawViolationV1("a/🟦️.ts", "if(args[0]===\"detach\")return hdiutil;")).toBeUndefined();
  expect(imageDetachLawViolationV1("x/💿️image-detach/🟦️.ts", spawned)).toBeUndefined();
  expect(imageDetachLawViolationV1("a/🟦️.ts", "// hdiutil detach\n/** hdiutil detach */ spawnSync('ls')")).toBeUndefined();
  expect(imageDetachLawViolationV1("a/🟦️.ts", "expect(calls).toEqual(['hdiutil detach /x'])")).toBeUndefined();
  expect(imageDetachLawViolationV1("a/🟦️.ts", "spawnSync('hdiutil',['info'])")).toBeUndefined();
  expect(imageDetachLawViolationV1("a/b.md", spawned)).toBeUndefined();
  expect(imageDetachLawViolationV1("a/🧪️tests/🟦️.ts", "expect(calls).toEqual([['hdiutil',['detach','/x']]])")).toBeUndefined();
  expect(imageDetachLawViolationV1("a/🧪️tests/🟦️.ts", spawned)).toContain("spawns");
});

function candidates(): readonly string[] {
  const found = spawnSync("git", ["grep", "--untracked", "-lIiE", law.tools, "--", ...law.extensions.map(extension => "*." + extension), ":!.🧬semio/🦑️repo/🎫️tickets"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 28 });
  if (found.status !== 0 && found.status !== 1) throw new Error("git grep failed: " + found.stderr);
  return found.stdout.split("\n").filter(Boolean);
}

test("no source file of the tree calls the disk image tools to detach, eject or unmount outside the port", () => {
  const violations = candidates().flatMap(path => { try { const found = imageDetachLawViolationV1(path, readFileSync(join(root, path), "utf8")); return found === undefined ? [] : [found]; } catch { return []; } });
  expect(violations).toEqual([]);
}, 600000);

test("only the module that owns a protected volume issues its owner capability", () => {
  const found = spawnSync("git", ["grep", "--untracked", "-lI", "issueProtectedImageOwnerV1(", "--", "*.ts", ":!.🧬semio/🦑️repo/🎫️tickets"], { cwd: root, encoding: "utf8", maxBuffer: 1 << 26 });
  const allowed = guarded.flatMap(row => row.modules);
  const strangers = found.stdout.split("\n").filter(Boolean).filter(path => !path.includes("💿️image-detach/") && !allowed.includes(path));
  expect(strangers).toEqual([]);
}, 600000);

test("the standalone gate copies equal the build of the port and import nothing but node built-ins", () => {
  const built = spawnSync("bun", ["build", join(root, dirname(law.standaloneBuild), "🟦️.ts"), "--target=node", "--format=esm"], { encoding: "utf8", maxBuffer: 1 << 26 }).stdout;
  expect(built.length).toBeGreaterThan(1000);
  for (const path of [law.standaloneBuild, ...law.standaloneCopies]) {
    const text = readFileSync(join(root, path), "utf8");
    expect(text.trimEnd()).toBe(built.trimEnd());
    expect([...text.matchAll(/^import .* from "([^"]+)"/gmu)].map(row => row[1]).every(name => name!.startsWith("node:"))).toBe(true);
  }
}, 120000);
