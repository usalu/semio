import { expect, test } from "bun:test";
import cases from "./release.cases.json";
import { digest, kept, release, startup } from "./release.mjs";

const deploy = (files: Record<string, string>) => release(new Map(Object.entries(files)));
const stable = (name: string) => !name.includes("/");
/** 🕸️ Every address a page or a bundle names, resolved inside one deployment. */
function closure(site: ReturnType<typeof deploy>) {
  const seen: string[] = [];
  for (const [name, bytes] of site.files) if (/\.(?:html|js|css)$/u.test(name)) for (const [, path] of decodeURI(bytes.toString("utf8")).matchAll(/["'`(]\/?((?:🧶️bundles|🔌️plugin-modules|renderer-modules|🖼️assets)[^"'`)]*)/gu)) seen.push(path!);
  return seen;
}

for (const change of cases.changes) test(`two deployments never mix: ${change.name}`, () => {
  const one = deploy(cases.deployment), two = deploy({ ...cases.deployment, [change.file]: change.to });
  for (const [name, bytes] of two.files) if (!stable(name) && one.files.has(name)) expect(one.files.get(name)!.toString()).toBe(bytes.toString());
  for (const site of [one, two]) for (const path of closure(site)) expect([...site.files.keys()].some(name => name === path || name.startsWith(`${path}/`))).toBe(true);
  const changed = [...two.files.keys()].filter(name => !one.files.has(name));
  if (stable(change.file)) expect(changed).toEqual([]);
  else expect(changed.some(name => name.endsWith(change.file.split("/").pop()!))).toBe(true);
});

test("a changed component leaves the shell's folders alone, a changed shell leaves the component's", () => {
  const one = deploy(cases.deployment);
  const folders = (file: string) => deploy({ ...cases.deployment, [file]: "other" }).trees.filter(tree => !one.trees.includes(tree)).map(tree => tree.split(".")[0]);
  expect(folders("🔌️plugin-modules/bim/component.js")).toEqual(["/🔌️plugin-modules", "/🧶️bundles"]);
  expect(folders("🧶️bundles/chunk.js")).toEqual(["/🧶️bundles"]);
});

test("source paths are not addresses, and the same input gives the same names", () => {
  const site = deploy(cases.deployment), app = [...site.files].find(([name]) => name.endsWith("/app.js"))![1].toString();
  expect(app).toContain('source="framework/🖼️assets/list"');
  expect(deploy(cases.deployment).trees).toEqual(site.trees);
});

test("digests match the browser's own SHA-256, large files are kept by content across deployments", async () => {
  const big = "x".repeat(100_000), one = deploy({ ...cases.deployment, "🔌️plugin-modules/bim/core.wasm.gz.bin": big }), two = deploy({ ...cases.deployment, "🔌️plugin-modules/bim/core.wasm.gz.bin": big, "🔌️plugin-modules/bim/component.js": "component two" });
  const web = new Uint8Array(await crypto.subtle.digest("SHA-256", new TextEncoder().encode(big)));
  expect(digest(big)).toBe([...web.slice(0, 8)].map(byte => byte.toString(16).padStart(2, "0")).join(""));
  const paths = Object.keys(kept(two, one).large);
  expect(paths.length).toBe(2);
  expect(new Set(Object.values(kept(two, one).large)).size).toBe(1);
  expect(kept(two, one).trees.length).toBeGreaterThan(two.trees.length);
});

test("the first visit's files are chosen by pattern", () => {
  const files = deploy(cases.deployment).files;
  expect(startup(files, ["🔌️plugin-modules.*/**component.js", "🧶️bundles.*/*.js"], () => 1).map(file => file.path.split("/").pop())).toEqual(["component.js", "app.js", "chunk.js"]);
});
