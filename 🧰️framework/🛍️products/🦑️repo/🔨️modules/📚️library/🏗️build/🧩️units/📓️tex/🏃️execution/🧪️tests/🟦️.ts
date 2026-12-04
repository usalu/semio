import {expect, test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";
import {tmpdir} from "node:os";
import {normalizeTexAuxV1, planTexUnitsV1, texUnitExecutorV1} from "../../🟦️.ts";
import {readUnitsPolicyV1} from "../../../🕸️graph/🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const digest = (text: string) => createHash("sha256").update(text).digest("hex");
test("TeX shares the normalized auxiliary vectors and stages dependency data privately", async () => {
  for (const row of fixture.aux) expect(normalizeTexAuxV1(row.text)).toBe(row.expected);
  const root = mkdtempSync(join(tmpdir(), "unit-tex-"));
  const write = (name: string, text: string) => {
    mkdirSync(dirname(name), {recursive: true});
    writeFileSync(name, text);
  };
  try {
    const files: Record<string, string> = fixture.files;
    for (const [name,text] of Object.entries(files)) write(join(root,name),text);
    write(join(root,"notes/base.aux"),"workspace sentinel");
    const {units} = planTexUnitsV1({files:Object.keys(files), read:name=>files[name]!},{policy:readUnitsPolicyV1(policy),toolchain:"Tectonic 0.16.9"});
    expect(units.map(unit=>unit.id)).toEqual(fixture.documents);
    const aux = fixture.aux[0]!;
    const execute = texUnitExecutorV1({workspace: root, outputRoot: join(root,"stage"), run: async (argv,{cwd})=>{
      expect(argv.slice(0,5)).toEqual(["tectonic","-X","compile","notes/ref.tex","--outdir"]);
      expect(readFileSync(join(cwd,"notes/base.aux"),"utf8")).toBe(aux.expected);
      expect(readFileSync(join(cwd,"notes/ref.tex"),"utf8")).toBe(files["notes/ref.tex"]);
      write(join(argv[5]!,"ref.aux"),aux.text);
      write(join(argv[5]!,"ref.pdf"),"%PDF fixture");
      write(join(argv[5]!,"ref.bbl"),"bibliography");
      return {code:0,output:""};
    }});
    const result = await execute({unit:units[1]!,key:"fixture",signal:new AbortController().signal,
      dependencies:[{unit:units[0]!.id,use:"interface",interfaceClosure:digest(aux.expected),outputClosure:"",artifact:aux.expected}]});
    expect(result.ok).toBe(true);
    expect(result.outputs).toBe(digest(digest("bibliography") + "\n" + digest("%PDF fixture")));
    expect(result.interface).toBe(digest("polyglot-tex-aux-v1\n" + aux.expected));
    expect(result.artifact).toBe(aux.expected);
    expect(readFileSync(join(root,"notes/base.aux"),"utf8")).toBe("workspace sentinel");
  } finally {rmSync(root,{recursive:true,force:true});}
});

test("TeX captures transitive local classes, packages and their source inputs", () => {
  const {files, inputs} = fixture.packageClosure;
  const {units} = planTexUnitsV1({files:Object.keys(files), read:name=>(files as Record<string,string>)[name]!},
    {policy:readUnitsPolicyV1(policy),toolchain:"Tectonic 0.16.9"});
  expect(units.map(unit=>unit.inputs)).toEqual([inputs]);
});
