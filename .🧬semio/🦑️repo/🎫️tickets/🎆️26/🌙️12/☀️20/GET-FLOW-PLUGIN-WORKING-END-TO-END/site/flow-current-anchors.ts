import { createHash } from "node:crypto";
import { readFile, realpath } from "node:fs/promises";
import { isAbsolute, relative, resolve, sep } from "node:path";
import Ajv from "ajv";
import fixture from "./flow-current-anchors.json" with { type: "json" };
import schema from "./flow-current-anchors.schema.json" with { type: "json" };

const [snapshot] = process.argv.slice(2);
if (!snapshot) throw Error("Provide the retained Flow component snapshot root");
const roots = { live: await realpath(process.cwd()), componentCut: await realpath(snapshot) };
const validator = new Ajv({ strict: true });
if (!validator.validate(schema, fixture)) throw Error(validator.errorsText());
const observed = { live: 0, componentCut: 0 };
const issues: { scope: string; path: string; status: string }[] = [];
const seen = new Set<string>();
for (const { path, sha256, scopes } of fixture.anchors) {
  if (isAbsolute(path) || path.includes("\\") || path.split("/").some(part => !part || part === "." || part === "..")) {
    throw Error("Flow source anchors require repository-relative paths");
  }
  for (const scope of scopes as Array<keyof typeof roots>) {
    const key = scope + "\0" + path;
    if (seen.has(key)) throw Error("Duplicate Flow source anchor");
    seen.add(key);
    const file = resolve(roots[scope], path);
    if (relative(roots[scope], file).startsWith(".." + sep)) throw Error("Flow source anchor escapes its root");
    try {
      if (await realpath(file) !== file) throw Error("redirected");
      const actual = createHash("sha256").update(await readFile(file)).digest("hex");
      if (actual === sha256) observed[scope]++;
      else issues.push({ scope, path, status: "digest changed" });
    } catch {
      issues.push({ scope, path, status: "unreadable or redirected" });
    }
  }
}
console.log(JSON.stringify({ observed, issues }));
if (issues.length) process.exitCode = 1;
