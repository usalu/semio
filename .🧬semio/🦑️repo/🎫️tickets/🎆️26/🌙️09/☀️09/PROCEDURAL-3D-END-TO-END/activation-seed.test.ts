import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createHash} from "node:crypto";
import {mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {join, resolve} from "node:path";
import fixture from "./activation-seed-vectors.json" with {type:"json"};

const instance = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts"));
const activation = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🟦️.ts"));
const identity = await import(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🔖️identity/🟦️.ts"));
const sha=(text:string)=>createHash("sha256").update(text).digest("hex");
const schema={type:"object",required:["version","plugin","directory","bridge","sourceA","sourceB","digestA","digestB","sourceDigest","supportDigest"],properties:{version:{const:1},...Object.fromEntries(["plugin","directory","bridge","sourceA","sourceB"].map(key=>[key,{type:"string",minLength:1}])),...Object.fromEntries(["digestA","digestB","sourceDigest","supportDigest"].map(key=>[key,{type:"string",pattern:"^[a-f0-9]{64}$"}]))},additionalProperties:false};

test("same-ID publication is bound to the activation receipt",async()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const db=new Database(":memory:"),root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"seed-"));
 try{
  const source=join(root,"source"),module=join(source,fixture.directory),layout={variant:"generation3d",profile:"prototype",activation:join(root,"activation"),modules:join(root,"modules"),extensions:join(root,"extensions")};
  mkdirSync(module,{recursive:true});
  mkdirSync(join(source,"🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim"),{recursive:true});
  mkdirSync(join(source,"🧵️shard"),{recursive:true});
  const supportName="🪞️vendor/🤝️bytecode-alliance/🪟️preview2-shim/a.js",supportFile=join(source,supportName);writeFileSync(supportFile,"support A");
  const font=join(root,"font"),fontName="🔤️guestslim-typst-fonts.bin";writeFileSync(font,"font A");
  const write=(text:string)=>writeFileSync(join(module,fixture.bridge),text);
  const support=await identity.activationFilesDigest(new Map([[fontName,font],[supportName,supportFile]]));
  const expectedComposite=sha(support+fixture.digestA);
  const receipt=activation.nextActivationReceipt(layout.variant,"prototype",[{pluginId:fixture.plugin,artifactSha256:expectedComposite,sourceContentSha256:fixture.sourceDigest}],undefined,1);
  const input={sourceModuleRoot:source,sourceReceipt:receipt,directoryName:()=>fixture.directory,fontAsset:font};
  write(fixture.sourceA);
  expect(await identity.activationComponentDigestV1(module)).toBe(fixture.digestA);
  expect(await instance.seedServeInstanceV1(layout as any,input)).toHaveLength(1);
  expect(readFileSync(join(layout.modules,fixture.directory,fixture.bridge),"utf8")).toBe(fixture.sourceA);
  const before=JSON.stringify(activation.readActivationReceipt(layout.activation));
  write(fixture.sourceB);
  expect(await identity.activationComponentDigestV1(module)).toBe(fixture.digestB);
  expect(db.query<{same:number},[string,string]>("select ?1 = ?2 as same").get(fixture.digestA,fixture.digestB)!.same).toBe(0);
  await expect(instance.seedServeInstanceV1(layout as any,input)).rejects.toThrow(`Activation artifact differs: ${fixture.plugin}`);
  expect(readFileSync(join(layout.modules,fixture.directory,fixture.bridge),"utf8")).toBe(fixture.sourceA);
  expect(JSON.stringify(activation.readActivationReceipt(layout.activation))).toBe(before);
  write(fixture.sourceA);writeFileSync(font,"font B");
  await expect(instance.seedServeInstanceV1(layout as any,input)).rejects.toThrow(`Activation artifact differs: ${fixture.plugin}`);
  expect(JSON.stringify(activation.readActivationReceipt(layout.activation))).toBe(before);
  writeFileSync(font,"font A");writeFileSync(supportFile,"support B");
  await expect(instance.seedServeInstanceV1(layout as any,input)).rejects.toThrow(`Activation artifact differs: ${fixture.plugin}`);
  expect(readFileSync(join(layout.modules,supportName),"utf8")).toBe("support A");
 }finally{db.close();rmSync(root,{recursive:true,force:true});}
});

test("an already copied A body stays A if source becomes B before publication",async()=>{
 const root=mkdtempSync(join(resolve(process.env.SEMIO_TEST_ARTIFACT_DIR!),"race-"));
 try{
  const source=join(root,"source"),module=join(source,fixture.directory),layout={variant:"generation3d",profile:"prototype",activation:join(root,"activation"),modules:join(root,"modules")};
  mkdirSync(module,{recursive:true});writeFileSync(join(module,fixture.bridge),fixture.sourceA);
  const input={sourceModuleRoot:source,pluginId:fixture.plugin,directoryName:fixture.directory,sourceContentSha256:fixture.sourceDigest,beforePublish:()=>writeFileSync(join(module,fixture.bridge),fixture.sourceB)};
  const staged=await instance.stageServeInstanceComponentV1(layout as any,input);
  expect(staged.artifactSha256).toBe(fixture.digestA);
  expect(readFileSync(join(layout.modules,fixture.directory,fixture.bridge),"utf8")).toBe(fixture.sourceA);
  expect(readFileSync(join(module,fixture.bridge),"utf8")).toBe(fixture.sourceB);
 }finally{rmSync(root,{recursive:true,force:true});}
});
