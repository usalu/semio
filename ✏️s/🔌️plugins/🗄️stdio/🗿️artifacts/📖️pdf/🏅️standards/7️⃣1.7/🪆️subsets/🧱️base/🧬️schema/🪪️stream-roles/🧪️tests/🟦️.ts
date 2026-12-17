import Parser from "web-tree-sitter";
import { dirname, join } from "node:path";
import { buildSchema } from "graphql";
import { parse as parseProtobuf } from "protobufjs";
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { isDeepStrictEqual } from "node:util";
import fixture from "../../../🧪️tests/🧫️fixtures/🪪️stream-roles/🔣️.json";
import replay from "../../../🧪️tests/🧫️fixtures/🪪️stream-roles/🪢️replay/🔣️.json";
import schema from "../🔣️.json";
import { valueSchema as valueSchema } from "@semio-tech/framework/value/schema";
import { ownedSnapshotSchema as snapshotSchema } from "../../📸️snapshot/📦️owned/🟦️.ts";
import { parsePdfAdmittedStreamRole, resolveIdentity, validateRoleInputs, validateRoleTransition, pageContent, closureOf, consumedInputs, generatorsOf } from "../🟦️.ts";
import type { PdfIndirectObject } from "../../📸️snapshot/📄️document/🟦️.ts";

test("PDF roles admit the same logical values as independent JSON Schema", () => {
  const independent = new Ajv({ strict: false }).addSchema(valueSchema).addSchema(snapshotSchema).compile(schema);
  for (const input of Object.values(fixture)) {
    expect(independent(input)).toBe(true);
    const admitted = parsePdfAdmittedStreamRole(input);
    expect(isDeepStrictEqual(admitted, input)).toBe(true);
  }
  const invalid = structuredClone(fixture.sampledRole); invalid.value.samples[0] = 4294967296;
  expect(independent(invalid)).toBe(false);
  expect(() => parsePdfAdmittedStreamRole(invalid)).toThrow();
  const foreign = {...fixture.fontRole,value:{...fixture.fontRole.value,program:{...fixture.fontRole.value.program,data:[0,255]}}};
  expect(independent(foreign)).toBe(false);expect(()=>parsePdfAdmittedStreamRole(foreign)).toThrow();
  expect(Object.keys(fixture)).toHaveLength(12);
});

test("PDF role identities distinguish generations and changed inputs require semantic payloads", () => {
  const role = parsePdfAdmittedStreamRole(fixture.role);
  const base: PdfIndirectObject[] = [
    { id: role.dependencies[1]!.owner, value: { kind: "stream", dict: [], data: [113, 32, 81], filters: [] } },
    { id: role.identity.owner, value: { kind: "dict", value: [{ key: "Contents", value: { kind: "ref", ...role.dependencies[1]!.owner } }] } }
  ];
  expect(resolveIdentity(base, { owner: { num: 7, gen: 3 }, path: [] })).toBeUndefined();
  expect(isDeepStrictEqual(pageContent([role], role.identity.owner), fixture.role.value.content)).toBe(true);
  const next = structuredClone(base); if (next[0]!.value.kind !== "stream") throw new Error("fixture stream"); next[0]!.value.data.push(113);
  expect(() => validateRoleInputs(base, next, [role], [])).toThrow();
  expect(() => validateRoleInputs(base, next, [role], [role])).not.toThrow();
  const omitted = structuredClone(role); omitted.dependencies = [];
  expect(() => validateRoleInputs(base, next, [role], [omitted])).toThrow("omits");
  const wrong = {...role,value:{kind:"metadataText" as const,text:"q Q"}};
  expect(() => validateRoleInputs(base, next, [role], [wrong])).toThrow("requires");
  expect(() => validateRoleInputs(base, next, [role], [role,role])).toThrow("duplicated");
  next[0]!.id.gen = 3;
  expect(() => validateRoleInputs(base, next, [role], [role])).toThrow();
});

test("PDF role dependencies are generators and every other consumed input is derived from them",() => {
  const ref=(num:number)=>({kind:"ref" as const,num,gen:0}),owner=(num:number)=>({num,gen:0});
  const dict=(...entries:[string,ReturnType<typeof ref>|{kind:"dict";value:{key:string;value:ReturnType<typeof ref>}[]}][])=>({kind:"dict" as const,value:entries.map(([key,value])=>({key,value}))});
  const objects:PdfIndirectObject[]=[
    {id:owner(1),value:dict(["Contents",ref(2)],["Resources",{kind:"dict",value:[{key:"Font",value:ref(3)}]}] as never)},
    {id:owner(2),value:{kind:"stream",dict:[],data:[113,32,81],filters:[]}},
    {id:owner(3),value:dict(["F1",ref(4)],["F2",ref(5)])},
    {id:owner(4),value:dict(["Descriptor",ref(6)])},{id:owner(5),value:dict(["Name",ref(6)])},{id:owner(6),value:dict()}
  ];
  const contents={owner:owner(1),path:[{kind:"entry" as const,key:"Contents"}]};
  const generators=generatorsOf(objects,contents);
  expect(generators).toHaveLength(2);
  expect(generators[1]).toEqual({owner:owner(1),path:[{kind:"entry",key:"Resources"},{kind:"entry",key:"Font"}]});
  const inputs=closureOf(objects,generators);
  expect(inputs.filter(input=>input.path.length===0).map(input=>input.owner.num).sort()).toEqual([2,3,4,5,6]);
  expect(inputs.length).toBe(generators.length+5);
  expect(isDeepStrictEqual(consumedInputs(objects,contents),inputs)).toBe(true);
  const font={owner:owner(4),path:[]};
  expect(closureOf(objects,[font]).map(input=>input.owner.num)).toEqual([4,6]);
  expect(closureOf(objects,[contents,font,contents]).length).toBe(inputs.length);
  const role={...parsePdfAdmittedStreamRole(fixture.role),identity:contents,dependencies:[contents,font]};
  const next=structuredClone(objects);next[5]!.value={kind:"dict",value:[{key:"Changed",value:{kind:"null"} as never}]};
  expect(()=>validateRoleInputs(objects,next,[role],[])).toThrow("requires");
  expect(()=>validateRoleInputs(objects,next,[role],[role])).not.toThrow();
});


test("PDF role GraphQL and protobuf facets retain typed word and reference contracts",async()=>{
  const graphql=buildSchema(await Bun.file(new URL("../../📸️snapshot/🔗️.graphql",import.meta.url)).text());
  expect(graphql.getType("PdfAdmittedStreamRole")).toBeDefined();
  expect(graphql.getType("PdfAdmittedStreamRoleInput")).toBeDefined();
  const root=parseProtobuf(await Bun.file(new URL("../../📸️snapshot/🛰️.proto",import.meta.url)).text()).root;
  root.resolveAll();
  const word=root.lookupType("semio.s_stdio_pdf_1_7.snapshot.PdfSampledWordRole");
  const input=fixture.sampledRole.value;const encoded=word.encode(word.create({samples:input.samples})).finish();
  expect(word.toObject(word.decode(encoded)).samples).toEqual(input.samples);
  const reference=root.lookupType("semio.s_stdio_pdf_1_7.snapshot.PdfArtifactRef");
  const artifact=fixture.referenceRole.value.reference;
  expect(reference.toObject(reference.decode(reference.encode(reference.create(artifact)).finish()))).toEqual(artifact);
});

test("PDF graph mutation protobuf facets carry exact admitted role words",async()=>{
  const root=parseProtobuf(await Bun.file(new URL("../../📸️snapshot/🛰️.proto",import.meta.url)).text()).root;
  for(const path of ["../../🔺️diff/🛰️.proto","../../🧬️mutations/📦️insert-object/🛰️.proto","../../🧬️mutations/🧹️remove-object/🛰️.proto","../../🧬️mutations/🔧️set-object-value/🛰️.proto"])parseProtobuf(await Bun.file(new URL(path,import.meta.url)).text(),root);
  root.resolveAll();
  for(const name of ["insert_object.InsertObjectMutation","remove_object.RemoveObjectMutation","set_object_value.SetObjectValueMutation"]){
    const type=root.lookupType(`semio.s_stdio_pdf_1_7.mutation.${name}`);
    const input={id:{num:9,gen:1},admittedStreamRoles:{modified:[{index:0,value:{identity:{owner:{num:9,gen:1}},dependencies:[{owner:{num:9,gen:1}}],value:{sampledWords:{samples:fixture.sampledRole.value.samples}}}}]}};
    const output=type.toObject(type.decode(type.encode(type.create(input)).finish()),{longs:Number}) as typeof input;
    expect(output.admittedStreamRoles.modified[0]!.value.value.sampledWords.samples).toEqual(fixture.sampledRole.value.samples);
    expect(output.id).toEqual(input.id);
  }
});

test("PDF neutral multiobject replay law has current role-aware receiving syntax",async()=>{

  expect(new Ajv({strict:true}).validate({type:"object",additionalProperties:false,required:["owners","texts","law","expectedRetainedOwner","physicalByteEditRefused","nativeOperatorNames"],properties:{owners:{type:"array",minItems:2,maxItems:2,items:{type:"object",additionalProperties:false,required:["num","gen"],properties:{num:{type:"integer",minimum:1},gen:{type:"integer",minimum:0,maximum:65535}}}},texts:{type:"array",items:{type:"string"},minItems:2,maxItems:2},law:{const:"pdf_stream_roles_multi_object_reorder_delete_and_path_refusal"},expectedRetainedOwner:{type:"object"},physicalByteEditRefused:{const:true},nativeOperatorNames:{type:"array",minItems:2,maxItems:2,items:{type:"string"}}}},replay)).toBe(true);
  const root=new URL("../../../../../../../../../../../../",import.meta.url).pathname;
  await Parser.init();const parser=new Parser();
  try{
    parser.setLanguage(await Parser.Language.load(join(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",root)),"out/tree-sitter-rust.wasm")));
    for(const path of ["./🦀️.rs","../🦀️.rs","../../🧬️mutations/🦀️.rs","../../🔺️diff/🦀️.rs","../../../🔮️oracles/🦀️.rs"]){
      const source=await Bun.file(new URL(path,import.meta.url)).text();const tree=parser.parse(source);
      try{expect(tree.rootNode.hasError()).toBe(false);if(path==="./🦀️.rs"){const law=tree.rootNode.namedChildren.find(node=>node.type==="function_item"&&node.childForFieldName("name")?.text===replay.law);expect(law).toBeDefined();expect(law!.text).toContain("special_edit");expect(law!.text).toContain("admitted_stream_roles:Some");expect(law!.text).toContain("PdfDiff {");expect(law!.text).toContain("protocol::apply_diff");}}finally{tree.delete();}
    }
  }finally{parser.delete();}
  expect(replay.nativeOperatorNames).toEqual(fixture.role.value.content.map(operator=>operator.op==="save"?"q":"Q"));
  const retained=replay.owners.filter(owner=>owner.num!==replay.owners[0]!.num);expect(retained).toEqual([replay.expectedRetainedOwner]);
});

test("PDF graph role deletion cannot erase native replacement obligations",()=>{
  const roles=replay.owners.map((owner,index)=>parsePdfAdmittedStreamRole({identity:{owner,path:[]},dependencies:[{owner,path:[]}],value:{kind:"metadataText",text:replay.texts[index]}}));
  const objects:PdfIndirectObject[]=replay.owners.map((id,index)=>({id,value:{kind:"stream",dict:[],filters:[],data:Array.from(new TextEncoder().encode(replay.texts[index]!))}}));
  expect(()=>validateRoleTransition(objects,[objects[1]!],roles,[roles[1]!],[])).not.toThrow();
  expect(()=>validateRoleTransition(objects,[],roles,[],[])).not.toThrow();
  expect(()=>validateRoleTransition(objects,[objects[1]!],roles,[roles[1]!,roles[0]!],[])).toThrow();
  const changed=structuredClone(objects);if(changed[0]!.value.kind!=="stream")throw Error("fixture");changed[0]!.value.data.push(0);
  expect(()=>validateRoleTransition(objects,changed,roles,[roles[1]!],[])).toThrow("replacement");
  expect(()=>validateRoleTransition(objects,changed,roles,roles,[roles[0]!])).not.toThrow();
  const consumed=parsePdfAdmittedStreamRole(fixture.role);
  const native:PdfIndirectObject={id:consumed.dependencies[1]!.owner,value:{kind:"stream",dict:[],filters:[],data:[113,32,81]}};
  const page:PdfIndirectObject={id:consumed.identity.owner,value:{kind:"dict",value:[{key:"Contents",value:{kind:"ref",...native.id}}]}};
  const removedConsumption:PdfIndirectObject={id:page.id,value:{kind:"dict",value:[]}};
  expect(()=>validateRoleTransition([native,page],[native,removedConsumption],[consumed],[],[])).not.toThrow();
  const changedNative=structuredClone(native);if(changedNative.value.kind!=="stream")throw Error("fixture");changedNative.value.data.push(0);
  expect(()=>validateRoleTransition([native,page],[changedNative,removedConsumption],[consumed],[],[])).toThrow("replacement");
});
