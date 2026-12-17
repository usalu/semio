import {deepStrictEqual, equal} from "node:assert";
import {createHash} from "node:crypto";
import {join} from "node:path";
import {Database} from "bun:sqlite";

const library = join(process.cwd(), "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const fixture = await Bun.file(join(library, "🕸️graph/🔍️projection/🧪️tests/scoped-task-inputs.json")).json();
const {buildTaskInputsV1, planBuildTasksV1} = await import(join(library, "🧮️task-model/🟦️.ts"));
const pin = fixture.live;
const directory = join(process.cwd(), ".cache/b/g/m/generations");
const pointer = Bun.file(join(directory, "current.json"));
const hash = (bytes: ArrayBuffer) => createHash("sha256").update(new Uint8Array(bytes)).digest("hex");
const bytes = await pointer.arrayBuffer();
equal(hash(bytes), pin.head);
const head = JSON.parse(new TextDecoder().decode(bytes));
equal(head.generation, pin.generation);
equal(head.manifest, pin.manifest);
const manifestFile = Bun.file(join(directory, "m", pin.manifest + ".json"));
equal(hash(await manifestFile.arrayBuffer()), pin.manifest);
const manifest = await manifestFile.json();
equal(manifest.assembly.sha256, pin.assembly);
const receipt = manifest.assembly.projectFrames[pin.owner];
equal(receipt.sha256, pin.frame);
const frame = Bun.file(join(directory, "o", pin.assembly + ".graph")).slice(receipt.offset, receipt.offset + receipt.length);
equal(hash(await frame.arrayBuffer()), pin.frame);
const member = await frame.json();
equal(member.name, pin.owner);
equal(member.fragment, manifest.owners[pin.owner].fragment);
const target = `${pin.owner}:${pin.target}:${pin.configuration}`;
const graph = {version: 1, projects: {[pin.owner]: member.project}, dependencies: []};
const plan = planBuildTasksV1(graph, {tasks: [target], excludeDependencies: true});
deepStrictEqual(plan.selected, [target]);
const semio = buildTaskInputsV1(graph, plan.tasks[target]);
deepStrictEqual(semio, pin.expected);
const sqlite = new Database(":memory:");
try {
  const oracle = sqlite.query(`
    SELECT 'file' AS kind, 0 AS exclude, replace(value, '{projectRoot}', ?2) AS pattern
    FROM json_each(?1) WHERE typeof(value) = 'text' AND value LIKE '{projectRoot}/%'
  `).all(JSON.stringify(member.project.targets[pin.target].inputs), member.project.root);
  deepStrictEqual(oracle.map(row => ({...row, exclude: Boolean(row.exclude)})), semio);
} finally {
  sqlite.close();
}
equal(hash(await pointer.arrayBuffer()), pin.head);
console.log(JSON.stringify(semio, null, 2));
