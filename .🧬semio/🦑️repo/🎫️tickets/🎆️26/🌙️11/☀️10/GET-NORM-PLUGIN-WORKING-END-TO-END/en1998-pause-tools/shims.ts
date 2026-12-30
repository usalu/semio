import { mkdirSync, writeFileSync, existsSync } from "node:fs"; import { dirname, join } from "node:path";
const [root, ...dirs] = process.argv.slice(2), live = "/Users/ueli/Documents/semio", from = join(live, process.env.LS!), seen = new Set<string>();
for (const d of dirs) for await (const f of new Bun.Glob("**/*.ts").scan({ cwd: join(root!, d), absolute: true })) if (!f.includes("node_modules")) for (const m of (await Bun.file(f).text()).matchAll(/["'](@semio-tech\/[^"'\s]+)["']/g)) seen.add(m[1]!);
let n = 0; for (const s of seen) { let p: string; try { p = Bun.resolveSync(s, from); } catch { console.log("unresolved", s); continue; }
  const own = p.startsWith(live + "/") && existsSync(join(root!, p.slice(live.length + 1))) ? join(root!, p.slice(live.length + 1)) : p, [, a, b, ...rest] = s.match(/^(@semio-tech)\/([^/]+)\/?(.*)$/)!, at = join(root!, "node_modules", a!, b!, rest[0] ? rest[0] : "index", rest[0] ? "index.ts" : "../index.ts");
  mkdirSync(dirname(at), { recursive: true }); const text = p.endsWith(".json") ? `import x from ${JSON.stringify(own)}; export default x;` : `export * from ${JSON.stringify(own)};` + (/export default/.test(await Bun.file(own).text()) ? `\nexport { default } from ${JSON.stringify(own)};` : "");
  writeFileSync(at, text); n++; } console.log(n, "forwarded");
