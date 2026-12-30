import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, relative } from "node:path";
import { renderTwinReport, runTwins } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🧬️twin-projection/🟦️.ts";

const vectors = process.argv[2]!;
const document = JSON.parse(readFileSync(vectors, "utf8"));
const dialect = document.cases.find((c: { name: string }) => c.name === "ts-shapes").files["fam/🧬️twin-dialect/🔣️.json"] as string;
const schema = (id: string, title: string, body: object) => JSON.stringify({ $schema: "http://json-schema.org/draft-07/schema#", $id: id, title, ...body }, null, 2) + "\n";
const files: Record<string, string> = {
  "fam/🧬️twin-dialect/🔣️.json": dialect,
  "fam/🧬️schema/ext/🔣️.json": schema("https://x.test/s/fam/ext/artifact.json", "En2Ext", { type: "object", properties: {}, $defs: { Case: { title: "Case", type: "object", required: ["label"], properties: { label: { type: "string" } } } } }),
  "fam/🧬️schema/a/🔣️.json": schema("https://x.test/s/fam/a/artifact.json", "En2Root", {
    type: "object", additionalProperties: false, required: ["code"],
    "x-semio-graphql-include": ["https://x.test/s/fam/ext/artifact.json#/$defs/Case"],
    "x-semio-graphql-scalar-refs": ["https://x.test/s/fam/ext/artifact.json#/$defs/Case/properties/label"],
    properties: { code: { type: "string", pattern: "^[a-z][a-z0-9_]*$" }, label: { anyOf: [{ $ref: "https://x.test/s/fam/ext/artifact.json#/$defs/Case/properties/label" }, { type: "null" }] }, tag: { type: ["string", "null"], pattern: "\\S" } },
  }),
  "fam/🧬️schema/a/🟦️.ts": "stale\n",
  "fam/🧬️schema/a/🔗️.graphql": "stale\n",
};
const root = mkdtempSync(join(tmpdir(), "isoI-"));
const put = (base: string, entries: Record<string, string>) => { for (const [path, text] of Object.entries(entries)) { const target = join(base, path); mkdirSync(dirname(target), { recursive: true }); writeFileSync(target, text); } };
const walk = (dir: string): string[] => readdirSync(dir).flatMap((name) => { const path = join(dir, name); return statSync(path).isDirectory() ? walk(path) : [path]; });
put(root, files);
const steps = [["check", "--under", "fam", "--strict", "--explain"], ["generate", "--under", "fam"], ["check", "--under", "fam", "--strict"]].map((argv) => {
  const report = runTwins(root, argv);
  const exit = report.problems.length > 0 || (argv[0] === "check" && (report.counts.drift > 0 || report.counts.style > 0)) ? 1 : 0;
  return { argv, exit, stdout: renderTwinReport(argv[0]!, report) };
});
const tree = Object.fromEntries(walk(root).map((path) => [relative(root, path).split("\\").join("/"), readFileSync(path, "utf8")]).sort(([a], [b]) => (Buffer.compare(Buffer.from(a), Buffer.from(b)))));
rmSync(root, { recursive: true });
const next = { name: "ts-pattern-and-graphql-records", files, steps, tree };
const line = JSON.stringify(next);
const lines = readFileSync(vectors, "utf8").split("\n");
const end = lines.indexOf("],");
const already = lines.findIndex((row) => row.startsWith('{"name":"ts-pattern-and-graphql-records"'));
if (already >= 0) lines[already] = line + (already === end - 1 ? "" : ",");
else { lines[end - 1] += ","; lines.splice(end, 0, line); }
writeFileSync(vectors, lines.join("\n"));
console.log(JSON.stringify(steps.map((s) => [s.exit, s.stdout.split("\n")[0]])), Object.keys(tree));
