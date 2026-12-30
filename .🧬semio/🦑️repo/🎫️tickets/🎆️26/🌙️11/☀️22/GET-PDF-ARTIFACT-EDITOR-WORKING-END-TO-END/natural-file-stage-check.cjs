const fs=require("node:fs");
const path=require("node:path");
const assert=require("node:assert/strict");
const {spawnSync}=require("node:child_process");
const {createRequire}=require("node:module");
const Ajv2020=createRequire(path.resolve("package.json"))("ajv/dist/2020").default;
const root=__dirname;
const source=path.join(root,"natural-file-stage-model.rs");
const scratch=path.join(root,"🗑️generated");
fs.mkdirSync(scratch,{recursive:true});
const binary=path.join(scratch,"natural-file-stage-model");
const cases=JSON.parse(fs.readFileSync(path.join(root,"natural-file-stage-cases.json"),"utf8"));
const schema=JSON.parse(fs.readFileSync(path.join(root,"natural-file-stage-schema.json"),"utf8"));
const valid=new Ajv2020().compile(schema);
const phases=["read","decode","encode","adopt","publish"];
function run(program,args){
  const result=spawnSync(program,args,{encoding:"utf8"});
  if(result.status!==0)throw Error(result.error?.message??result.stderr);
  return result.stdout.trim();
}
function frame([version,code,bytes,source,work,owner,raw],expected){
  const buffer=Buffer.alloc(18);
  buffer[0]=version;buffer[1]=code;buffer.writeBigUInt64LE(BigInt(bytes),2);buffer.writeBigUInt64LE(BigInt(source),10);
  return [(owner??expected).join(","),raw??buffer.toString("hex"),work].join("/");
}
const expected=cases.map(({owner,route,records})=>{
  let before;
  return records.map(([version,code,bytesConsumed,sourceBytes,workUnits,actual,raw])=>{
    if(route!=="natural"||actual&&String(actual)!==String(owner))return "foreign";
    const next={version,phase:phases[code],bytesConsumed,sourceBytes,workUnits};
    if(raw!==undefined||!valid(next)||BigInt(bytesConsumed)>BigInt(sourceBytes))return "malformed";
    if(before){
      const reverted=phases.indexOf(next.phase)<phases.indexOf(before.phase)||next.sourceBytes!==before.sourceBytes||BigInt(next.bytesConsumed)<BigInt(before.bytesConsumed)||BigInt(next.workUnits)<BigInt(before.workUnits);
      if(reverted)return "regressed";
      if(JSON.stringify(next)===JSON.stringify(before))return "duplicate";
    }
    before=next;
    return "publish";
  });
});
run("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",source,"-o",binary]);
const serial=cases.flatMap(scenario=>[scenario.owner.join(","),scenario.route,scenario.records.map(record=>frame(record,scenario.owner)).join(";")]);
const actual=run(binary,serial).split("\n").map(line=>line.trim().split(" "));
assert.deepEqual(actual,expected);
console.log("Checkpoint custody, stages and independent Ajv/BigInt oracle passed",actual.flat().length,"observations");
