import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {parse} from "@iarna/toml";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {stdioPreparationCommandV1} from "../../../../🧩️composition/🛠️prepare/🟦️.ts";
test("only the declared Stdio preparation commands use one production entry", () => {
  const valid = new Ajv().validate({
    type: "object", required: ["version", "manifests", "cadOutputs", "cases"], additionalProperties: false,
    properties: {
      version: { const: 1 },
      manifests: { type: "array", minItems: 1, uniqueItems: true, items: { type: "string" } },
      cadOutputs: { type: "array", minItems: 1, uniqueItems: true, items: { type: "string" } },
    cases: { type: "array", minItems: 1 },
    },
  }, fixture);
  expect(valid).toBe(true);
  const root = resolve(process.cwd(), "🌎️hub/🧩️compositions/🗄️stdio");
  const crate = resolve(root, "📦️packages/🦀️rust");
  const entry = resolve(crate, "🛠️prepare/📜️script.ts");
  using db = new Database(":memory:");
  db.exec("create table commands(name text primary key)");
  for (const command of ["prepare", "prepare-catalog-definition"]) {
    db.query("insert into commands values(?)").run(command);
  }
  for (const {args, expected} of fixture.cases) {
    const owner = args.length===2&&args[0]==="prepare-owner"&&db.query("select ? GLOB '[a-z]*' AND ? NOT GLOB '*[^a-z0-9-]*' ok").get(args[1],args[1]) as {ok:number}|false;
    const reference = owner && owner.ok===1 ? "prepare-owner" : args.length === 1 && db.query("select name from commands where name=?").get(args[0]) ? args[0] : null;
    expect(stdioPreparationCommandV1(args) ?? null).toBe(reference);
    expect(reference).toBe(expected);
  }
  for (const name of fixture.manifests) {
    const path = resolve(root, name);
    const text = readFileSync(path, "utf8");
    const native = Bun.TOML.parse(text) as any;
    const independent = parse(text) as any;
    const preparation = native.package.metadata.semio.preparation;
    expect(preparation).toEqual(independent.package.metadata.semio.preparation);
    expect(resolve(dirname(path), preparation.script)).toBe(entry);
    expect(preparation.command[0]).toBe("composition");
    expect(stdioPreparationCommandV1(preparation.command.slice(1))).toBeDefined();
  }
  const client = JSON.parse(readFileSync(resolve(crate, "📋️project.json"), "utf8"));
  const owner = JSON.parse(readFileSync(resolve(crate, "🛠️prepare/📋️project.json"), "utf8"));
  for (const command of ["prepare", "prepare-catalog-definition"]) {
    expect(client.targets["composition-" + command].dependsOn).toEqual([owner.name + ":" + command]);
    expect(owner.targets[command].options.command).toBe("repo ./📜️script.ts composition " + command);
  }
  const cadManifest = parse(readFileSync(resolve(root, fixture.cadOutputs[0]), "utf8")) as any;
  const cadRecipe = cadManifest.package.metadata.semio.preparation;
  const cadTarget = owner.targets["prepare-owner-stdio-cad"];
  expect(cadTarget?.options.command).toBe(["repo", "./📜️script.ts", ...cadRecipe.command].join(" "));
  const cadOutputs = fixture.cadOutputs.map(path => "{projectRoot}/../../../" + path);
  expect([...cadTarget.outputs].sort()).toEqual([...cadOutputs].sort());
  expect(owner.targets.prepare.dependsOn).toContain("prepare-owner-stdio-cad");
  expect(cadOutputs.some(path => owner.targets.prepare.outputs.includes(path))).toBe(false);
  expect(readFileSync(entry, "utf8")).toContain("runStdioPreparationV1(");
  const play = JSON.parse(readFileSync(resolve(process.cwd(), "🏢️semio-tech/🎡️play/📋️project.json"), "utf8"));
  const job = play.targets.build.metadata.semio.release.jobs.find((row: {id: string}) => row.id === "stdio-catalog-definition");
  expect(job.command).toEqual(["repo", "./📜️script.ts", "composition", "prepare-catalog-definition"]);
  expect(resolve(process.cwd(), job.root, job.command[1])).toBe(entry);
});
