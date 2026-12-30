import assert from "node:assert/strict";
import {posix, win32, resolve} from "node:path";
import Ajv from "ajv";
import cases from "./energyplus-oracle-platforms.json";
import versions from "./energyplus-oracle-versions.json";
import {candidates, reportsEnergyPlusVersion, resolveCandidate} from "./energyplus-oracle-locator.ts";
import {oracleBinaryRelativePathV1, oracleManifest, validateOracleManifest} from "../../../../../../../✏️s/🔌️plugins/🔋️energy/🔮️oracles/🛠️toolchain/🟦️.ts";

const ajv = new Ajv();
const validate = ajv.compile({type:"array", minItems:6, maxItems:6, items:{type:"object", additionalProperties:false, required:["platform","style","binary","openstudio"], properties:{platform:{type:"string",pattern:"^(darwin|linux|win32)-(arm64|x64)$"},style:{enum:["windows","posix"]},binary:{enum:["energyplus","energyplus.exe"]},openstudio:{enum:["openstudio","openstudio.exe"]}}}});
assert.ok(validate(cases), JSON.stringify(validate.errors));
const validateVersions = ajv.compile({type:"array", minItems:1, items:{type:"object", additionalProperties:false, required:["output","accepted"], properties:{output:{type:"string"},accepted:{type:"boolean"}}}});
assert.ok(validateVersions(versions), JSON.stringify(validateVersions.errors));
for (const row of versions) assert.equal(reportsEnergyPlusVersion(row.output,"25.2.0"), row.accepted, row.output);
const manifest = oracleManifest(resolve(import.meta.dir,"../../../../../../.."));
const tool = manifest.tools.find(tool => tool.tool === "openstudio")!;
assert.deepEqual(cases.map(row=>row.platform).sort(), Object.keys(tool.platforms).sort());
const unknownExecutable = structuredClone(manifest);
unknownExecutable.tools[0]!.executableBinaries.push("unlistedExecutable");
assert.throws(() => validateOracleManifest(unknownExecutable), /executable closure/);
for (const row of cases) {
  const path = row.style === "windows" ? win32 : posix;
  const root = row.style === "windows" ? "C:\\repo" : "/repo";
  const binary = oracleBinaryRelativePathV1(tool, "energyplus", row.platform);
  assert.equal(binary, `EnergyPlus/${row.binary}`);
  assert.equal(oracleBinaryRelativePathV1(tool, "openstudio", row.platform), `bin/${row.openstudio}`);
  assert.equal(oracleBinaryRelativePathV1(tool, "energyplusIdd", row.platform), "EnergyPlus/Energy+.idd");
  const rows = candidates(path,path.join(root,"ticket"),path.join(root,"external"),path.join(root,"managed"),binary);
  assert.deepEqual(rows.map(item=>item.path), [path.join(root,"ticket","🗑️generated","energyplus-oracle","runtime",row.binary),path.join(root,"external","EnergyPlus",row.binary),path.join(root,"managed","EnergyPlus",row.binary)]);
  for (const chosen of rows) {
    let setups = 0;
    const result = await resolveCandidate(rows,"25.2.0",{exists:p=>p===chosen.path,version:(_p,v)=>v==="25.2.0",setup:async()=>{setups++}});
    assert.equal(result.source,chosen.source); assert.equal(setups,0);
  }
  let ready=false, setups=0;
  const provisioned=await resolveCandidate(rows,"25.2.0",{exists:p=>ready && p===rows[2].path,version:()=>true,setup:async()=>{setups++;ready=true}});
  assert.equal(provisioned.source,"managed"); assert.equal(setups,1);
  await assert.rejects(resolveCandidate(rows,"25.2.0",{exists:()=>true,version:()=>false,setup:async()=>{}}),/did not provide EnergyPlus/);
  await assert.rejects(resolveCandidate(rows,"25.2.0",{exists:()=>false,version:()=>false,setup:async()=>{throw Error("toolchain refused")}}),/toolchain refused/);
}
console.log("PASS: six pinned platform paths, selection, setup and strict version/refusal");
