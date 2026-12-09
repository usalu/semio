import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
const ROOT = "/Users/ueli/Documents/semio/";
const E = ROOT + "🧰️framework/🔨️modules/📚️compiler/📖️syntax/🟨️ecma/🟦️.ts";
const R = ROOT + "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🛣️ecma-command-routes/🟦️.ts";
const { ecmaTokens, ecmaProgram } = await import(E);
const { ecmaCommandRouterModule } = await import(R);
const [mode, out] = [process.argv[2], process.argv[3]];

const strip = (value) => JSON.parse(JSON.stringify(value, (key, row) => (key === "start" || key === "end" ? undefined : row)));
const canon = (value) => Array.isArray(value) ? value.map(canon) : value && typeof value === "object" ? Object.fromEntries(Object.keys(value).sort().map((key) => [key, canon(value[key])])) : value;
function evaluate(name, content, max = 32) {
  let tokens, program, router;
  try {
    tokens = [...ecmaTokens(content)].map((token) => token.expressions ? [token.kind, token.text, token.expressions.map((span) => span.text)] : [token.kind, token.text]);
    const tree = ecmaProgram(content);
    program = JSON.stringify(tree === null ? null : canon(strip(tree)));
    router = ecmaCommandRouterModule(content, { analyzer: "typescript", allowedRoles: [], maxDelegationStatements: max });
  } catch (error) { return null; }
  return { name, content, max, tokens, program, router };
}

let seed = 12345;
const random = (n) => { seed = (seed * 1103515245 + 12345) & 0x7fffffff; return seed % n; };
function mutate(content) {
  const lines = content.split("\n"), kind = random(8), at = random(lines.length);
  if (kind === 0) lines.splice(at, 1);
  else if (kind === 1) lines.splice(at, 0, lines[at]);
  else if (kind === 2) return content.replace(/\b(Script|BundleScript|ScriptRouter|runScriptMain|receiveScriptProcessInvocation|resolve|runCmd)\b/, (m) => m + "X");
  else if (kind === 3) return content.replace(/\bconst\b/, "let");
  else if (kind === 4) return content.replace(/process\.env/, "process.envs");
  else if (kind === 5) lines.splice(at, 1, lines[at].slice(0, Math.max(1, lines[at].length >> 1)));
  else if (kind === 6) return content.replace(/\.register\(/, ".registerX(");
  else lines.splice(at, 0, "foo();");
  return lines.join("\n");
}

const files = execFileSync("git", ["ls-files", "-z", "--cached", "--others", "--exclude-standard"], { cwd: ROOT, maxBuffer: 1 << 28 }).toString().split("\0").filter(Boolean).filter((p) => !p.startsWith(".🧬semio/"));
const scripts = files.filter((p) => /\/📦️packages\/[^/]*\/.*📜️script\.ts$/u.test(p)).sort();
const hash = (text) => createHash("sha256").update(text).digest("hex");
const others = files.filter((p) => /\.(?:tsx?|m?js|cjs)$/u.test(p) && !scripts.includes(p) && !p.includes("node_modules")).map((p) => [hash(p), p]).sort().map(([, p]) => p);
const read = (p) => { try { return readFileSync(ROOT + p, "utf8"); } catch { return null; } };

const { synthetic } = await import("./census2-ecma-synthetic.mjs");
const cases = [];
const push = (item) => { if (item) cases.push(item); };
for (const [name, content, max] of synthetic) push(evaluate("synthetic:" + name, content, max ?? 32));
const real = [];
for (const p of scripts) { const content = read(p); if (content !== null) { const item = evaluate("script:" + p, content); if (item) { real.push(item); } } }
const small = others.map((p) => [p, read(p)]).filter(([, c]) => c !== null && c.length < 60000);
const big = others.map((p) => [p, read(p)]).filter(([, c]) => c !== null && c.length >= 60000).slice(0, 25);
const otherItems = [];
for (const [p, c] of [...small.slice(0, mode === "full" ? 450 : 4000), ...big]) { const item = evaluate("file:" + p, c); if (item) otherItems.push(item); }
const mutated = [];
const mutateCount = mode === "full" ? 6 : 1;
for (const item of real) for (let i = 0; i < mutateCount; i++) { const m = evaluate(`mutant:${item.name}#${i}`, mutate(item.content)); if (m) mutated.push(m); }

if (mode === "full") {
  mkdirSync(out.replace(/\/[^/]*$/, ""), { recursive: true });
  writeFileSync(out, JSON.stringify({ cases: [...cases, ...real, ...otherItems, ...mutated] }));
  const all = [...cases, ...real, ...otherItems, ...mutated];
  console.error("full", all.length, "router true:", all.filter((c) => c.router).length, "program non-null:", all.filter((c) => c.program).length, "real true:", real.filter((c) => c.router).length, "/", real.length);
} else {
  const budget = (items, count, limit) => items.filter((c) => c.content.length < limit).slice(0, count);
  const trueReal = real.filter((c) => c.router && c.content.length < 8000), falseReal = real.filter((c) => !c.router && c.content.length < 8000);
  const chosen = [...cases, ...trueReal.filter((_, i) => i % Math.max(1, Math.floor(trueReal.length / 25)) === 0), ...falseReal.filter((_, i) => i % Math.max(1, Math.floor(falseReal.length / 15)) === 0), ...budget(otherItems.filter((_, i) => i % 5 === 0), 50, 5000), ...budget(mutated.filter((_, i) => i % 4 === 0), 90, 6000)];
  const total = chosen.reduce((n, c) => n + c.content.length, 0);
  writeFileSync(out, JSON.stringify({ cases: chosen }) + "\n");
  console.error("fixture", chosen.length, "bytes", total, "router true:", chosen.filter((c) => c.router).length, "program non-null:", chosen.filter((c) => c.program).length);
}
