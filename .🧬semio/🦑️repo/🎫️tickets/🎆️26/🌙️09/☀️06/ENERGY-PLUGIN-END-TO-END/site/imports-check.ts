/** 🧷️ Every relative import of energy's interface files and patched shell files finds its export in the site source, without a type check.
 * usage: repo tools exec --light bun -- <this file> <site source> */
import {readFileSync, readdirSync} from "node:fs";
import {join, resolve} from "node:path";

const root = resolve(process.argv[2]!), energy = "✏️s/🔌️plugins/🔋️energy";
const walk = (folder: string): string[] => readdirSync(join(root, folder), {withFileTypes: true}).flatMap(entry =>
  entry.isDirectory() ? ["node_modules", "🧪️tests"].includes(entry.name) ? [] : walk(folder + "/" + entry.name) : /\.tsx?$/u.test(entry.name) ? [folder + "/" + entry.name] : []);
const patched = [...readFileSync(join(import.meta.dirname, "../energy-site-shell.patch"), "utf8").matchAll(/^\+\+\+ b\/(.+)$/gmu)].map(match => match[1]!);
const entries = [...walk(energy), ...patched];
let failures = 0;
for (const entry of entries) {
  const built = await Bun.build({entrypoints: [join(root, entry)], target: "browser", packages: "external", throw: false,
    plugins: [{name: "styles", setup(build) {build.onLoad({filter: /\.(css|svg|png|wasm)$/u}, () => ({contents: "export default \"\";", loader: "js"}));}}]});
  for (const log of built.logs.filter(log => log.level === "error")) {failures++; console.log(`[imports] ${entry.split("/").slice(-3).join("/")}: ${log.message.slice(0, 200)}`);}
}
console.log(`[imports] ${entries.length} files, ${failures} error(s)`);
