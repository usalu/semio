from pathlib import Path
from hashlib import sha256
import json
ticket=Path(__file__).parent
stage=ticket/"🗑️generated"/"cargo-target-evidence"
stage.mkdir(parents=True,exist_ok=True)
prior=ticket/"🗑️generated"/"cargo-test-mode"
prior_manifest=json.loads((prior/"stage.json").read_text())
broker_path=next(k for k in prior_manifest["candidates"] if k.endswith("/🟦️.ts"))
broker=(prior/"broker.ts").read_text()
assert sha256(broker.encode()).hexdigest()=="f749df8221580a6ef55e47c68501b19cf77c06c49a54c36f82312d3bf75da4a0"
root=Path(broker_path).parent
target=root/"🎯️target-evidence"/"🟦️.ts"
schema_target=root/"🎯️target-evidence"/"🧬️schema"/"🔣️.json"
assert not target.exists() and not schema_target.exists()
schema={"$schema":"http://json-schema.org/draft-07/schema#","title":"Cargo Target Peak Evidence V1","type":"object","additionalProperties":False,"required":["version","identity","megabytes"],"properties":{"version":{"const":1},"identity":{"type":"array","minItems":9,"maxItems":9,"items":[{"type":"string","minLength":1},{"const":"test"},{"type":"string","minLength":1},{"type":"string","minLength":1},{"type":"string","minLength":1},{"type":"string","pattern":"^[a-f0-9]{64}$"},{"anyOf":[{"type":"integer","minimum":1,"maximum":4294967295},{"type":"null"}]},{"enum":["off","thin","other",None]},{"type":"string","minLength":1}],"additionalItems":False},"megabytes":{"type":"integer","minimum":1,"maximum":9007199254740991}}}
source='''import {createHash,randomUUID} from "node:crypto";
import {mkdirSync,readFileSync,readdirSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";

export type CargoTargetEvidenceKeyV1=readonly [string,"test",string,string,string,string,number|null,"off"|"thin"|"other"|null,string];
export type CargoTargetEvidenceUnitV1=Readonly<{package:string;version:string;crate:string;source:string;manifestDir:string;primary:boolean;testMode?:boolean;target:string;codegenUnits?:number;lto?:"off"|"thin"|"other"}>;

/** 🎯 Resolves a primary rustc test to exactly one metadata owner and target, with an explicit configuration digest. */
export function cargoTargetEvidenceKeyV1(metadata:unknown,unit:CargoTargetEvidenceUnitV1,profile:string,configurationKey:string):CargoTargetEvidenceKeyV1|undefined {
 if(unit.primary!==true||unit.testMode!==true||!unit.target||!profile||!/^[a-f0-9]{64}$/u.test(configurationKey)||!unit.manifestDir||!unit.source)return;
 if(unit.codegenUnits!==undefined&&(!Number.isInteger(unit.codegenUnits)||unit.codegenUnits<1||unit.codegenUnits>4294967295))return;
 if(unit.lto!==undefined&&!["off","thin","other"].includes(unit.lto))return;
 if(!metadata||typeof metadata!=="object")return;
 const value=metadata as {packages?:unknown;workspace_members?:unknown};
 if(!Array.isArray(value.packages)||!Array.isArray(value.workspace_members))return;
 const members=value.workspace_members;
 const packages=value.packages.filter((p:any)=>p&&typeof p.id==="string"&&p.id.length>0&&members.includes(p.id)&&p.name===unit.package&&p.version===unit.version&&typeof p.manifest_path==="string"&&resolve(dirname(p.manifest_path))===resolve(unit.manifestDir));
 if(packages.length!==1||!Array.isArray(packages[0].targets))return;
 const matches=packages[0].targets.filter((t:any)=>t&&typeof t.name==="string"&&t.name.length>0&&Array.isArray(t.kind)&&t.kind.length===1&&t.kind[0]==="test"&&typeof t.src_path==="string"&&t.src_path.length>0&&resolve(t.src_path)===resolve(unit.source)&&t.name.replaceAll("-","_")===unit.crate);
 if(matches.length!==1)return;
 return Object.freeze([packages[0].id,"test",matches[0].name,unit.target,profile,configurationKey,unit.codegenUnits??null,unit.lto??null,resolve(unit.source)]);
}

const keyText=(key:CargoTargetEvidenceKeyV1):string=>JSON.stringify(key);
const folder=(directory:string,key:CargoTargetEvidenceKeyV1):string=>join(directory,"cargo-target-peaks-v1",createHash("sha256").update(keyText(key),"utf8").digest("hex"));

/** 📝 Appends immutable evidence; independent files make concurrent writers a max-on-read operation. */
export function writeCargoTargetPeakV1(directory:string,key:CargoTargetEvidenceKeyV1,megabytes:number):void {
 if(!Number.isSafeInteger(megabytes)||megabytes<=0)return;
 try {const path=folder(directory,key);mkdirSync(path,{recursive:true});writeFileSync(join(path,randomUUID()+".json"),JSON.stringify({version:1,identity:key,megabytes}),{flag:"wx"});} catch {}
}

/** 🏔 Reads the largest valid record for precisely this key. */
export function readCargoTargetPeakV1(directory:string,key:CargoTargetEvidenceKeyV1):number|undefined {
 try {
  const path=folder(directory,key),identity=keyText(key);let maximum:number|undefined;
  for(const name of readdirSync(path)){
   if(!/^[a-f0-9-]{36}\\\\.json$/u.test(name))continue;
   try {const text=readFileSync(join(path,name),"utf8");if(text.length>16384)continue;const row=JSON.parse(text);
    if(row.version===1&&JSON.stringify(row.identity)===identity&&Number.isSafeInteger(row.megabytes)&&row.megabytes>0)maximum=Math.max(maximum??0,row.megabytes);
   }catch{}
  }
  return maximum;
 }catch{return;}
}
'''
old='import { cargoRecordedPeakMegabytesV1, writeCargoPeakHintV1 } from "../../../🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts";'
assert broker.count(old)==1
broker=broker.replace(old,old+'\\nimport {cargoTargetEvidenceKeyV1,writeCargoTargetPeakV1} from "./🎯️target-evidence/🟦️.ts";')
needle='growth?: GrantGrowthPortV1; hintDirectory?: string;'
assert broker.count(needle)==1
broker=broker.replace(needle,'growth?: GrantGrowthPortV1; hintDirectory?: string; targetEvidence?: Readonly<{metadata:unknown;configurationKey:string}>;')
old='  const leaveHint = (request: AdmitRequestV1, predictedBytes: number): void => { if (options.hintDirectory !== undefined) writeCargoPeakHintV1(options.hintDirectory, request.package, Math.ceil(predictedBytes / 1048576)); };'
new='  const leaveHint = (request: AdmitRequestV1, predictedBytes: number, profile: string): void => { if (options.hintDirectory !== undefined) { const megabytes=Math.ceil(predictedBytes / 1048576); writeCargoPeakHintV1(options.hintDirectory, request.package, megabytes); if(options.targetEvidence) { const key=cargoTargetEvidenceKeyV1(options.targetEvidence.metadata,request,unitEffectiveProfileV1(request,profile),options.targetEvidence.configurationKey); if(key)writeCargoTargetPeakV1(options.hintDirectory,key,megabytes); } } };'
assert broker.count(old)==1
broker=broker.replace(old,new)
assert broker.count('leaveHint(request, predictedBytes)')==2
broker=broker.replace('leaveHint(request, predictedBytes)','leaveHint(request, predictedBytes, pass.profile)')
broker=broker.replace('";\\nimport {cargoTargetEvidenceKeyV1','";\nimport {cargoTargetEvidenceKeyV1')
source=source.replace(chr(92)*2+".json",chr(92)+".json")
files={"target.ts":source,"schema.json":json.dumps(schema,indent=2)+"\n","broker.ts":broker}
for name,value in files.items():(stage/name).write_text(value)
manifest={"bases":prior_manifest["bases"],"priorCandidates":{broker_path:{"sha256":"f749df8221580a6ef55e47c68501b19cf77c06c49a54c36f82312d3bf75da4a0"}},"newPaths":[str(target),str(schema_target)],"candidates":{str(target):{"file":"target.ts","sha256":sha256(source.encode()).hexdigest()},str(schema_target):{"file":"schema.json","sha256":sha256(files["schema.json"].encode()).hexdigest()},broker_path:{"file":"broker.ts","sha256":sha256(broker.encode()).hexdigest()}}}
(stage/"stage.json").write_text(json.dumps(manifest,ensure_ascii=False,indent=2)+"\n")
print(stage)
