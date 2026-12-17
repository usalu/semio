/** 🧬️ Contract: the code digest of a warden is the SHA-256 of the files the schema names (`Sources`), in order, and the program the loop starts (`Entry`) is one of them; both are data of the schema, not imports of the loop, so the compiler wrapper that reads the warden state does not seal the warden program with it.
 * @see ../../🧬️schema/🔣️.json
 * @see ../../🔁️loop/🟦️.ts */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,truncateSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,normalize,join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import sourceFixture from "./inventory-mutation.json" with {type:"json"};
import {HOST_WARDEN_ENTRY_V1,HOST_WARDEN_SOURCES_V1} from "../../🟦️.ts";
import {hostWardenCodeDigestV1} from "../../🔁️loop/🟦️.ts";

const python=testPythonV1()??Bun.which("python3")??"python3",decoder=new TextDecoder(),loop=fileURLToPath(new URL("../../🔁️loop/🟦️.ts",import.meta.url));

test("the code digest of a warden is the SHA-256 of the files the schema names, in order, and the program it starts is one of them",()=>{
 expect(HOST_WARDEN_SOURCES_V1).toEqual(schema.definitions.Sources.const);
 expect(HOST_WARDEN_ENTRY_V1).toBe(schema.definitions.Entry.const);
 expect(HOST_WARDEN_SOURCES_V1).toContain(HOST_WARDEN_ENTRY_V1);
 expect(HOST_WARDEN_SOURCES_V1).toContain(sourceFixture.ledger);
 for(const source of ["../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🟦️.ts","../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json"])expect(HOST_WARDEN_SOURCES_V1).toContain(source);
 for(const path of HOST_WARDEN_SOURCES_V1)expect(existsSync(fileURLToPath(new URL(path,`file://${loop}`))),path).toBe(true);
 const done=Bun.spawnSync([python,"-I","-c","import hashlib,os,sys\nbase=os.path.dirname(sys.argv[1]);h=hashlib.sha256()\nfor path in sys.argv[2:]:\n h.update(open(os.path.normpath(os.path.join(base,path)),'rb').read())\nprint(h.hexdigest()[:16])",loop,...HOST_WARDEN_SOURCES_V1]);
 expect(decoder.decode(done.stderr)).toBe("");
 expect(decoder.decode(done.stdout).trim()).toBe(hostWardenCodeDigestV1());
});

test("every file that a source of the warden imports directly is itself a source, so a change of the law, the gate it reads or the policy it enforces restarts the running warden on the new code",()=>{
 const base=dirname(loop),listed=new Set(HOST_WARDEN_SOURCES_V1.map(path=>normalize(join(base,path)))),missing=new Set<string>();
 for(const source of listed){
  if(!source.endsWith(".ts")||!source.includes("/🛡️warden/"))continue;
  for(const match of readFileSync(source,"utf8").matchAll(/(?:from|import)\s*\(?\s*["'](\.[^"']+\.(?:ts|json))["']/gu)){
   const path=normalize(join(dirname(source),match[1]!));
   if(!listed.has(path))missing.add(path.slice(path.indexOf("/🧰️framework/")+1));
  }
 }
 expect([...missing].sort()).toEqual([]);
});


test("the running digest follows authored source inventory changes and refuses unsafe files",()=>{
 const artifacts=process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir();
 mkdirSync(artifacts,{recursive:true});
 const area=mkdtempSync(join(artifacts,"wd-")),workspace=join(area,"workspace"),base=join(workspace,"loop"),schemaFolder=join(workspace,"🧬️schema");
 const inventory=join(schemaFolder,"🔣️.json"),sources=sourceFixture.sources;
 const writeInventory=(paths:readonly string[])=>writeFileSync(inventory,JSON.stringify({definitions:{Sources:{const:paths},Entry:{const:"../entry.ts"}}}));
 const digest=()=>hostWardenCodeDigestV1(workspace,base);
 const oracle=()=>{
  const actual=Bun.spawnSync([python,"-I","-c","import hashlib,json,pathlib,sys\nbase=pathlib.Path(sys.argv[1]);inventory=pathlib.Path(sys.argv[2]);h=hashlib.sha256()\nfor path in json.loads(inventory.read_text(encoding='utf-8'))['definitions']['Sources']['const']:\n h.update((base/path).read_bytes())\nprint(h.hexdigest()[:16])",base,inventory]);
  expect(actual.exitCode).toBe(0);
  return decoder.decode(actual.stdout).trim();
 };
 try{
  mkdirSync(base,{recursive:true});mkdirSync(schemaFolder);
  writeFileSync(join(base,"🟦️.ts"),"loop");writeFileSync(join(workspace,"entry.ts"),"entry");
  writeFileSync(join(workspace,"added.ts"),"new source");
  writeInventory(sources);
  const old=digest();expect(old).toBe(oracle());
  writeFileSync(join(workspace,"entry.ts"),"entry changed");expect(digest()).toBe(oracle());expect(digest()).not.toBe(old);
  writeFileSync(join(workspace,"entry.ts"),"entry");expect(digest()).toBe(old);
  writeInventory([...sources,sourceFixture.add]);
  const next=digest();expect(next).toBe(oracle());expect(next).not.toBe(old);
  writeInventory([sourceFixture.add,...sources]);
  expect(digest()).toBe(oracle());expect(digest()).not.toBe(next);
  writeInventory(sources);
  expect(digest()).toBe(old);

  writeFileSync(join(area,"outside.ts"),"outside");
  writeInventory([...sources,sourceFixture.escape]);
  expect(digest).toThrow();
  writeInventory([...sources,sourceFixture.duplicate]);
  expect(digest).toThrow();
  writeInventory(sources.filter(path=>path!=="../🧬️schema/🔣️.json"));
  expect(digest).toThrow();

  const large=join(base,sourceFixture.oversized.source);
  writeFileSync(large,"");truncateSync(large,sourceFixture.oversized.bytes);
  writeInventory([...sources,sourceFixture.oversized.source]);
  expect(digest).toThrow();
  const external=join(area,"external");
  mkdirSync(external);writeFileSync(join(external,"file.ts"),"outside through a link");
  symlinkSync(external,join(workspace,"alias"),process.platform==="win32"?"junction":"dir");
  writeInventory([...sources,sourceFixture.linked]);
  expect(digest).toThrow();
 }finally{rmSync(area,{recursive:true,force:true});}
});
