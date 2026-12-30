import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const root = resolve(process.argv[2] ?? "/Users/ueli/Documents/jack.semio-tech.com");
const expectedSite = process.argv[3] ?? "1ba7dc19a9814cbe";
const withParameters = process.argv.includes("--parameters");
const structuredErrors = process.argv.includes("--structured-errors");
const manifest = JSON.parse(await readFile(join(root, "semio-site.json"), "utf8"));
if (manifest.site !== expectedSite) throw new Error(`Expected site ${expectedSite}, found ${manifest.site}`);
for (const name of ["try/app.js", "try/trinity_jack_lsp.js", "try/trinity_jack_lsp_bg.wasm"]) {
  const bytes = await readFile(join(root, name));
  const row = manifest.files.find((entry: { path: string }) => entry.path === name);
  if (!row || row.bytes !== bytes.length || row.sha256 !== createHash("sha256").update(bytes).digest("hex")) throw new Error(`Manifest mismatch: ${name}`);
}
const fixtures = "🧰️framework/🔨️modules/🕸️graph/🗣️dsl/🧪️tests/🧫️fixtures/🎓️acceptance";
const graphs = JSON.parse(await readFile(join(fixtures, "🕸️graphs/🔣️.json"), "utf8")).graphs;
const areas = ["🧭️matching", "🧮️expressions", "➕️aggregation", "📊️projection", "🌐️unicode", "⚖️predicates", "🛤️paths"];
if (process.argv.includes("--extended")) areas.push("💬️formatting", "🔀️with-unwind", "❔️optional", "🪆️union-subquery", "🚨️errors", "🚧️limits");
const cases = (await Promise.all(areas.map(async area => JSON.parse(await readFile(join(fixtures, area, "🔣️.json"), "utf8")).cases))).flat();
const { initSync, JackLspSession } = await import(pathToFileURL(join(root, "try/trinity_jack_lsp.js")).href);
initSync({ module: await readFile(join(root, "try/trinity_jack_lsp_bg.wasm")) });
const session = new JackLspSession();
let id = 0;
const send = (method: string, params: object, request = true) => JSON.parse(session.handleMessageJson(JSON.stringify({ jsonrpc: "2.0", ...(request ? { id: ++id } : {}), method, params })));
function matches(expected: any, actual: any): boolean {
  if (typeof expected === "number") return typeof actual === "number" && Math.abs(expected - actual) <= 1e-9 * Math.max(Math.abs(expected), Math.abs(actual));
  if (Array.isArray(expected)) return Array.isArray(actual) && expected.length === actual.length && expected.every((value, index) => matches(value, actual[index]));
  if (expected && typeof expected === "object") {
    if ("$node" in expected) return actual?.type === "node" && actual.id === expected.$node;
    if ("$edge" in expected) return actual?.type === "edge" && actual.id === expected.$edge;
    if ("$path" in expected) return actual?.type === "path" && Array.isArray(actual.items) && expected.$path.length === actual.items.length && expected.$path.every((value: string, index: number) => actual.items[index]?.type === (index % 2 ? "edge" : "node") && actual.items[index]?.id === value);
    return actual && typeof actual === "object" && !Array.isArray(actual) && Object.keys(expected).length === Object.keys(actual).length && Object.keys(expected).every(key => matches(expected[key], actual[key]));
  }
  return expected === actual;
}
const { plainPreviewValue } = await import(pathToFileURL(join(root, "try/app.js")).href);

function rowsMatch(expected: any[], actual: any[], ordered: boolean): boolean {
  actual = actual.map(row => row.map(plainPreviewValue));
  if (expected.length !== actual.length) return false;
  if (ordered) return matches(expected, actual);
  const remaining = [...actual];
  return expected.every(row => {
    const index = remaining.findIndex(found => matches(row, found));
    if (index < 0) return false;
    remaining.splice(index, 1);
    return true;
  });
}
const exclusions: { id: string; reason: string }[] = [];
const failures: { id: string; reason: string }[] = [];
let passed = 0;
try {
  if (!send("initialize", { locale: "en", capabilities: {} })[0]?.result) throw new Error("Could not initialize the staged WASM");
  for (const entry of cases) {
    if (entry.parameters !== undefined && !withParameters) { exclusions.push({ id: entry.id, reason: "tested release does not accept a parameter bag" }); continue; }
    if (entry.limits !== undefined) { exclusions.push({ id: entry.id, reason: "LSP preview does not accept fixture limit overrides" }); continue; }
    if (entry.expect.error?.code !== undefined && !structuredErrors) { exclusions.push({ id: entry.id, reason: "tested release does not expose the engine diagnostic code" }); continue; }
    if (entry.expect.effects !== undefined || entry.expect.graphAfter !== undefined) { exclusions.push({ id: entry.id, reason: "fixture checks graph effects, outside read-only replay" }); continue; }
    const graph = graphs[entry.graph];
    if (!graph) { failures.push({ id: entry.id, reason: `unknown fixture graph ${entry.graph}` }); continue; }
    const snapshot = {
      nodes: graph.nodes.map((node: { label?: string }) => ({ ...node, name: node.label })),
      edges: graph.edges.map((edge: { source: string; target: string; sourcePort?: string; targetPort?: string }) => ({ ...edge, source: edge.sourcePort ? `${edge.source}@${edge.sourcePort}` : edge.source, target: edge.targetPort ? `${edge.target}@${edge.targetPort}` : edge.target })),
    };
    const loaded = send("jack/loadSnapshot", { json: JSON.stringify(snapshot) })[0];
    if (loaded?.result !== null) { failures.push({ id: entry.id, reason: `snapshot load failed: ${JSON.stringify(loaded)}` }); continue; }
    const result = send("jack/runQuery", { source: entry.query, locale: "en", parameters: entry.parameters })[0];
    if (entry.expect.error) {
      if (!result?.error) { failures.push({ id: entry.id, reason: `expected refusal, got ${JSON.stringify(result)}` }); continue; }
      if (entry.expect.error.code !== undefined && result.error.data?.code !== entry.expect.error.code) {
        failures.push({ id: entry.id, reason: `expected diagnostic code ${entry.expect.error.code}, got ${JSON.stringify(result.error)}` });
        continue;
      }
      if (entry.expect.error.at !== undefined) {
        const uri = `file:///read-${id}.jack`;
        const messages = send("textDocument/didOpen", { textDocument: { uri, languageId: "jack", version: 1, text: entry.query } }, false);
        const diagnostics = messages.find((message: { method?: string }) => message.method === "textDocument/publishDiagnostics")?.params?.diagnostics ?? [];
        if (result.error.data?.range) diagnostics.push(result.error.data);
        const before = Buffer.from(entry.query).subarray(0, entry.expect.error.at).toString("utf8");
        const line = before.split("\n").length - 1, character = before.split("\n").at(-1)!.length;
        const contains = diagnostics.some((diagnostic: any) => {
          const start = diagnostic.range?.start, end = diagnostic.range?.end;
          if (!start || !end) return false;
          const point = [line, character], first = [start.line, start.character], last = [end.line, end.character];
          const compare = (a: number[], b: number[]) => a[0] - b[0] || a[1] - b[1];
          return compare(first, point) <= 0 && (compare(point, last) < 0 || (compare(first, point) === 0 && compare(point, last) === 0));
        });
        send("textDocument/didClose", { textDocument: { uri } }, false);
        if (!contains) {
          failures.push({ id: entry.id, reason: `no diagnostic range contains byte ${entry.expect.error.at}: ${JSON.stringify(diagnostics)}` });
          continue;
        }
      }
    } else {
      const emptyScript = ["formatting/empty-query","formatting/comment-only-query"].includes(entry.id);
      if(emptyScript){
        if(!result?.error && matches({results:[],changes:[]},result?.result) && matches([],entry.expect.columns) && matches([],entry.expect.rows)) { passed++; continue; }
        failures.push({id:entry.id,reason:`expected a successful zero-statement response, got ${JSON.stringify(result)}`});
        continue;
      }
      const table = result?.result?.results?.[0];
      if (result?.error || result?.result?.results?.length !== 1 || table?.truncated || !matches(entry.expect.columns, table?.columns) || !rowsMatch(entry.expect.rows, table?.rows ?? [], entry.expect.ordered)) {
        failures.push({ id: entry.id, reason: `expected ${JSON.stringify(entry.expect)}, got ${JSON.stringify(result)}` }); continue;
      }
    }
    passed++;
  }
} finally { session.free(); }
console.log(JSON.stringify({ site: manifest.site, total: cases.length, passed, excluded: exclusions.length, exclusions, failed: failures.length, failures }, null, 2));
if (failures.length) process.exitCode = 1;
