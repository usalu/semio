import {verifyFiniteInputV1} from "../../../../../../../../🔨️modules/🏃️process/🔌️stdio/🧪️tests/input.ts";
import inputCases from "./input-transport.json" with {type:"json"};
import {expect, test} from "bun:test";
import Ajv from "ajv";
import {mkdirSync, mkdtempSync, realpathSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {compileIgnoreV1, scanSharedV1} from "../../../../../🤝️shared-worktree/🚧️boundary/🟦️.ts";
import fixture from "./🔣️.json";
import selectors from "../../🔣️.json";
import transport from "../🔣️.json";

const binary = process.env.SEMIO_UNITS_TEST_REPO;
const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
const worker = process.env.SEMIO_UNITS_TEST_WORKER ?? binary;

test.skipIf(!binary || !artifacts)("public units plan inventories a Git-less root with the replica boundaries", async () => {
  const box = mkdtempSync(join(realpathSync(artifacts!), "units-inventory-")), root = join(box, "root");
  try {
    mkdirSync(root);
    for (const path of fixture.files) {
      const file = join(root, path);
      mkdirSync(dirname(file), {recursive: true});
      writeFileSync(file, "");
    }
    const ignore = fixture.ignore.join("\n") + "\n";
    writeFileSync(join(root, ".gitignore"), ignore);
    const external = join(box, "outside");
    mkdirSync(external);
    writeFileSync(join(external, "dangling.py"), "failure = 1\n");
    symlinkSync(external, join(root, "symlink"), process.platform === "win32" ? "junction" : "dir");
    mkdirSync(join(root, ".git"));
    writeFileSync(join(root, ".git", "HEAD"), "ref: refs/heads/main\n");
    const oracle = (await scanSharedV1(root, compileIgnoreV1(ignore))).entries.filter(entry => entry.kind === "file");
    for (const [language, wanted] of Object.entries(fixture.expected)) {
      const selector: Readonly<{names:readonly string[]; suffixes:readonly string[]; foldedSuffixes:readonly string[]}> = selectors.sources[language as keyof typeof selectors.sources];
      const found = oracle.map(entry => entry.path).filter(path => {
        const name = path.split("/").at(-1)!;
        return selector.names.includes(name) || selector.suffixes.some(suffix => name.endsWith(suffix)) || selector.foldedSuffixes.some(suffix => name.toLowerCase().endsWith(suffix));
      }).sort();
      expect(found).toEqual(wanted);
      const projected = Bun.spawnSync([worker!, transport.definitions.Worker.const.argument], {cwd:root, stdin:Buffer.from(JSON.stringify({version:1,language})), stdout:"pipe", stderr:"pipe"});
      expect(projected.exitCode, projected.stderr.toString()).toBe(0);
      const response = JSON.parse(projected.stdout.toString());
      expect(new Ajv({strict:true}).validate(transport.definitions.Response, response)).toBe(true);
      expect(response.files).toEqual(found);
    }
    const run = Bun.spawnSync([binary!, "units", "plan", "--for=python", "--root", root, "--json", "--language=en"], {cwd: process.cwd(), stdout: "pipe", stderr: "pipe"});
    expect(run.exitCode, run.stderr.toString()).toBe(0);
    expect(run.stderr.toString()).toContain("units:inventory:native");
    const graph = JSON.parse(run.stdout.toString());
    const validator = new Ajv({strict: false});
    expect(validator.validate({type:"object", required:["units"], properties:{units:{type:"array", items:{type:"object", required:["sources"], properties:{sources:{type:"array", items:{type:"string"}}}}}}}, graph)).toBe(true);
    expect([...new Set<string>(graph.units.flatMap((unit: {sources: string[]}) => unit.sources))].sort()).toEqual(fixture.expected.python);
    writeFileSync(join(root, "pkg", "number7.py"), "");
    writeFileSync(join(root, ".gitignore"), ignore + "pkg/number[[:digit:]].py\n");
    const fallback = Bun.spawnSync([binary!, "units", "plan", "--for=python", "--root", root, "--json", "--language=en"], {cwd:process.cwd(), stdout:"pipe", stderr:"pipe"});
    expect(fallback.exitCode, fallback.stderr.toString()).toBe(0);
    expect(fallback.stderr.toString()).toContain("units:inventory:replica");
    expect(JSON.parse(fallback.stdout.toString())).toEqual(graph);
  } finally {rmSync(box, {recursive: true, force: true});}
}, 60_000);

verifyFiniteInputV1(worker,transport.definitions.Worker.const,inputCases);

test.skipIf(!worker)("rejects an oversized request with a valid JSON prefix", () => {
  const port = transport.definitions.Worker.const;
  const prefix = JSON.stringify({version: 1, language: "go"}).padEnd(port.maximumRequestBytes);
  const result = Bun.spawnSync([worker!, port.argument], {
    stdin: Buffer.from(prefix + "x"), stdout: "pipe", stderr: "pipe",
  });
  expect(result.exitCode).toBe(2);
  expect(result.stdout.length).toBe(0);
});
