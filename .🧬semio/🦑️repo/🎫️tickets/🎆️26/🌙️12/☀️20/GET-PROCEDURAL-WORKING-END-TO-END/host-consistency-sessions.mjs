/** 🕸️ Lists members of hand-written engine session types in the bundled host that no built engine class declares: `node host-consistency-sessions.mjs <diagnostics.json> <capture> <engines>`. */
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
const live = join(import.meta.dirname, "../../../../../../..");
const ts = createRequire(join(live, "package.json"))("typescript");
const [report, capture, engines] = process.argv.slice(2);
const parse = (path) => ts.createSourceFile(path, readFileSync(path, "utf8"), ts.ScriptTarget.ESNext, true);
const members = (list) => list.map((member) => ({ name: member.name?.getText(), optional: Boolean(member.questionToken), callable: ts.isMethodSignature(member) || ts.isMethodDeclaration(member) })).filter((member) => member.name && member.callable);
const classes = [];
for (const directory of [join(engines, "flow"), ...readdirSync(join(engines, "wasm-packages")).map((entry) => join(engines, "wasm-packages", entry))])
  for (const file of readdirSync(directory).filter((name) => name.endsWith(".d.ts") && !name.endsWith(".wasm.d.ts")))
    ts.forEachChild(parse(join(directory, file)), (node) => ts.isClassDeclaration(node) && classes.push({ name: node.name.text, methods: new Set(members([...node.members]).map((member) => member.name)) }));
for (const path of JSON.parse(readFileSync(report, "utf8")).modules) {
  const file = [join("/Users/ueli/.l/3f08/hostcheck/overlay", path), join(capture, path)].find(existsSync);
  if (!file || !/\.tsx?$/u.test(path)) continue;
  const visit = (node) => {
    if ((ts.isInterfaceDeclaration(node) || ts.isTypeLiteralNode(node))) {
      const wanted = members([...node.members]);
      const scored = classes.map((engine) => [engine, wanted.filter((member) => engine.methods.has(member.name)).length]).sort((a, b) => b[1] - a[1])[0];
      if (scored[1] >= 4 && scored[1] >= wanted.length / 2) {
        const missing = wanted.filter((member) => !classes.some((engine) => engine.name === scored[0].name && engine.methods.has(member.name))).map((member) => member.name + (member.optional ? "?" : ""));
        if (missing.length) console.log(path.split("🧱️elements/").at(-1), node.name?.text ?? "literal", scored[0].name, missing.join(" "));
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(parse(file));
}
