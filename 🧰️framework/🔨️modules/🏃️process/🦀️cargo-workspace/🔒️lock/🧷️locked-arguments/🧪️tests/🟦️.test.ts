/** 🧷️ Contract: every vector of the Cargo lockfile argument policy is what the TypeScript module and the independent Python oracle both answer, the policy lists no lock operation as a reading subcommand, and the refusal text names the lock command in both languages.
 * @see ../🧬️schema/🔣️.json */
import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import Ajv from"ajv";
import{requireTestToolV1}from"../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import grant from"../../../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🧬️schema/🔣️.json";
import schema from"../🧬️schema/🔣️.json";
import vectors from"./vectors.json";
import pathOnlyVectors from"./path-only.json";
import{cargoLockOperationV1,cargoLockOutOfDateTextsV1,cargoLockPathOnlyV1,cargoLockTextsV1,lockedCargoArgumentsV1}from"../🟦️.ts";

test("the vectors are closed under their schema",()=>{
 const validate=new Ajv({strict:true}).compile({...schema.definitions.Vector});
 for(const row of vectors)expect(validate(row),row.name).toBe(true);
});

test("the module and the independent oracle answer every vector",()=>{
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url))],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout) as{locked:string[];operation:boolean}[];
 expect(answers.length).toBe(vectors.length);
 for(const[index,row]of vectors.entries()){
  expect([...lockedCargoArgumentsV1(row.args)],row.name).toEqual(row.locked);
  expect(cargoLockOperationV1(row.args),row.name).toBe(row.operation);
  expect(answers[index]!.locked,row.name).toEqual(row.locked);
  expect(answers[index]!.operation,row.name).toBe(row.operation);
 }
});

test("a locked invocation stays unchanged and the lock operation is never reading",()=>{
 const policy=schema.definitions.Policy.const;
 for(const row of vectors)expect([...lockedCargoArgumentsV1(row.locked)],row.name).toEqual(row.locked);
 for(const name of policy.lockOperations)expect(policy.reading).not.toContain(name);
 expect(policy.valueFlags).toEqual(grant.definitions.Policy.const.globalValueFlags);
 expect(grant.definitions.Policy.const.lockCommands).toEqual(policy.lockOperations);
});

test("the out-of-date refusal names the lock command in English and German",()=>{
 const texts=cargoLockOutOfDateTextsV1("/w","/w/Cargo.toml");
 for(const text of[texts.en,texts.de]){expect(text).toContain("/w");expect(text).toContain("repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path /w/Cargo.toml");}
 expect(texts.en).not.toBe(texts.de);
 expect(texts.de).toContain("veraltet");
});

test("the path-only rule of the refresh answers every vector as the independent oracle does",()=>{
 const validate=new Ajv({strict:true}).compile({...schema.definitions.PathOnlyVector});
 for(const row of pathOnlyVectors)expect(validate(row),row.name).toBe(true);
 const run=spawnSync(requireTestToolV1("python"),["-I",fileURLToPath(new URL("./🐍️oracle.py",import.meta.url)),"path-only"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const answers=JSON.parse(run.stdout) as boolean[];
 expect(answers.length).toBe(pathOnlyVectors.length);
 for(const[index,row]of pathOnlyVectors.entries()){expect(cargoLockPathOnlyV1(row.before,row.after),row.name).toBe(row.pathOnly);expect(answers[index],row.name).toBe(row.pathOnly);}
 expect(pathOnlyVectors.some(row=>row.pathOnly)&&pathOnlyVectors.some(row=>!row.pathOnly)).toBe(true);
});

test("the registry-changed refusal names the explicit lock command in both languages",()=>{
 const texts=cargoLockTextsV1("registryChanged","/w","/w/Cargo.toml");
 for(const text of[texts.en,texts.de])expect(text).toContain("-- update --workspace --manifest-path /w/Cargo.toml");
 expect(texts.de).toContain("wiederhergestellt");
});
