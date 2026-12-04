import {expect, test} from "bun:test";
import {mkdirSync, mkdtempSync, readFileSync, realpathSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname, join} from "node:path";
import {limitsFilesV1} from "../../🟦️.ts";
import {runLimitsCliV1} from "../../⌨️command/🟦️.ts";
import Ajv from "ajv";
import transport from "../🔣️.json";
import policy from "../../🔣️.json";
import fixture from "./🔣️.json";
import inputCases from "./input-transport.json";
import {verifyFiniteInputV1} from "../../../../../../../../🔨️modules/🏃️process/🔌️stdio/🧪️tests/input.ts";

test("physical limits inventory has one deterministic budget for overlapping inputs", async () => {
  const box = mkdtempSync(join(realpathSync(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir()), "limits-inventory-")), root = join(box, "root");
  try {
    for (const path of fixture.files) {
      const file = join(root, path);
      mkdirSync(dirname(file), {recursive:true});
      writeFileSync(file, "");
    }
    const external = join(box, "outside");
    mkdirSync(external);
    writeFileSync(join(external, "ghost.py"), "");
    symlinkSync(external, join(root, "src", "linked"), process.platform === "win32" ? "junction" : "dir");
    if (process.platform !== "win32") symlinkSync(join(external, "ghost.py"), join(root, "src", "link.py"));
    const bounds = {...policy,limits:{...policy.limits,maximumFiles:fixture.maximumFiles}};
    const oracle=(maximum:number)=>{
      const result=Bun.spawnSync([process.env.SEMIO_TOOL_PYTHON??"python3","-I",join(import.meta.dir,"🐍️.py"),root,join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"../../🔣️.json"),String(maximum)]);
      expect(result.exitCode,result.stderr.toString()).toBe(0);
      return JSON.parse(result.stdout.toString());
    };
    expect(oracle(fixture.maximumFiles)).toEqual(fixture.expected);
    expect(limitsFilesV1(root, fixture.paths, bounds)).toEqual(fixture.expected);
    expect(limitsFilesV1(root, [...fixture.paths].reverse(), bounds)).toEqual(fixture.expected);
    const files = ["src/z.ts","src/z.ts","src/nested/c.ts","src/nested/b.py"];
    expect(limitsFilesV1(root, files, {...bounds,limits:{...bounds.limits,maximumFiles:2}})).toEqual({files:["src/nested/b.py","src/nested/c.ts"],manifests:[],truncated:true});
    if(process.env.SEMIO_LIMITS_TEST_REPO){
      const output=join(box,"native.json");
      const result=Bun.spawnSync([process.env.SEMIO_LIMITS_TEST_REPO,transport.definitions.Worker.const.argument],{cwd:root,stdin:Buffer.from(JSON.stringify({version:1,paths:fixture.paths,output}))});
      expect(result.exitCode,result.stderr.toString()).toBe(0);
      const validator=new Ajv({strict:true});
      const full=readFileSync(output);
      expect(JSON.parse(result.stdout.toString())).toEqual({version:1,bytes:full.length});
      const {inputs,...catalogue}=JSON.parse(full.toString("utf8"));
      expect(validator.validate({...transport.definitions.Inventory,definitions:transport.definitions},{inputs,...catalogue})).toBe(true);
      expect(catalogue).toEqual(oracle(policy.limits.maximumFiles));
      expect(inputs).toEqual([{path:"Cargo.toml",directory:false},{path:"src",directory:true}]);
    }
    const output:string[]=[],notices:string[]=[];
    const result=await runLimitsCliV1(root,["src","--json"],{SEMIO_LANGUAGE:"en"},line=>output.push(line),{directory:root,notice:line=>notices.push(line),check:{contract:null}});
    expect([0,1]).toContain(result);
    expect(output).toHaveLength(1);
    expect(JSON.parse(output[0]!).files).toBe(4);
    expect(notices.length).toBeGreaterThan(0);
    const stop=new AbortController();stop.abort();
    expect(await runLimitsCliV1(root,["src","--json"],{SEMIO_LANGUAGE:"en"},line=>output.push(line),{directory:root,notice:()=>{},check:{signal:stop.signal}})).toBe(130);
    expect(output).toHaveLength(1);
  } finally {rmSync(box, {recursive:true,force:true});}
});

verifyFiniteInputV1(process.env.SEMIO_LIMITS_TEST_REPO,transport.definitions.Worker.const,inputCases);
