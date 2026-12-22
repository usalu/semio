import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {machineDirectoryV1,readMachineSigningFingerprintV1} from "../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🗝️machine/🟨️.mjs";
import {STABLE_IDENTITY_POLICY_V1 as policy} from "../../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {fleetFetchContextV1} from "../../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟦️.ts";
import {readBuiltArtifactsManifestV1,writeBuiltArtifactsManifestV1} from "../../../../../../📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🏗️built-artifacts/🟦️.ts";
import {releaseArtifactIdentityV1,shareReleaseArtifactsV1} from "../🟦️.ts";
import vectors from "./cache.json" with {type:"json"};

const environment={SEMIO_REPO_SIGNING:"auto",SEMIO_FLEET_FETCH:"off"};

test("release cache selection is identified independently by the published signer",()=>{
 const oracle=spawnSync("python3",["-I","-c",String.raw`import hashlib,json,sys
data=json.load(sys.stdin)
policy=data['policy']
for row in data['cases']:
    key=data['toolchain']
    if row['platform']=='darwin' and row['mode']!='off':
        pin=data['machine'+row['pin']] if row['pin'] else None
        req=policy['requirement'].format(identifier=policy['identifiers']['repo'],sha1=pin)
        key=hashlib.sha256(json.dumps([key,policy['version'],req],separators=(',',':')).encode()).hexdigest() if pin else None
    print(json.dumps(key))`],{input:JSON.stringify({...vectors,policy: {version:policy.version,identifiers:policy.identifiers,requirement:policy.requirement}}),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const expected=oracle.stdout.trim().split("\n").map(line=>JSON.parse(line)??undefined);
 const actual=vectors.cases.map(row=>releaseArtifactIdentityV1(vectors.toolchain,row.platform,{SEMIO_REPO_SIGNING:row.mode},row.pin==="A"?vectors.machineA:row.pin==="B"?vectors.machineB:undefined));
 expect(actual).toEqual(expected);
 expect(actual[0]).not.toBe(actual[1]);
});

test("cold publication creates one bundle and warm reuse refuses a wrong signer even with matching manifest data",async()=>{
 const area=mkdtempSync(join(tmpdir(),"release-cache-pin-")),home=join(area,"home"),base=join(area,"output"),machine=machineDirectoryV1(home),state=join(machine,policy.machine.state);
 const names=["repo","release-source.json","repo-dispatch"],executables=[names[0]!,names[2]!];
 let builds=0;
 const writePin=(pin:string)=>writeFileSync(state,JSON.stringify({version:policy.version,sha1:pin,subject:"fixture",keychain:"absent",notAfter:"fixture",createdAtMs:1}),{mode:0o600});
 const writeBundle=(pin:string)=>{for(const name of names)writeFileSync(join(base,name),pin);};
 const request={kind:"native-repo",name:"repo-release",sourceClosure:"a".repeat(64),identity:"b".repeat(64),base,artifacts:names,executables,context:fleetFetchContextV1(environment,area),say:()=>{}} as const;
 const options={home,platform:"darwin",environment,run:(tool:string,args:string[])=>{
  expect(tool).toBe(policy.tool);
  const pin=readFileSync(args.at(-1)!,"utf8"),expression=policy.requirement.replace("{identifier}",policy.identifiers.repo).replace("{sha1}",pin);
  return args[0]==="-d"?{status:0,output:expression}:{status:args.includes("-R="+expression.replace("designated => ",""))?0:1,output:""};
 }};
 try{
  mkdirSync(machine,{recursive:true});mkdirSync(base);
  if(process.platform!=="win32"){writeFileSync(join(machine,"pin-target"),JSON.stringify({version:policy.version,sha1:vectors.machineA,subject:"fixture",keychain:"absent",notAfter:"fixture",createdAtMs:1}));symlinkSync(join(machine,"pin-target"),state);expect(readMachineSigningFingerprintV1({home,platform:"darwin"})).toBeUndefined();rmSync(state);}
  expect(readMachineSigningFingerprintV1({home,platform:"darwin"})).toBeUndefined();
  writeFileSync(state,"{" );expect(readMachineSigningFingerprintV1({home,platform:"darwin"})).toBeUndefined();
  writeFileSync(state," ".repeat(policy.machine.stateMaximumBytes+1));expect(readMachineSigningFingerprintV1({home,platform:"darwin"})).toBeUndefined();rmSync(state);
  const build=async()=>{builds++;writePin(vectors.machineA);writeBundle(vectors.machineA);};
  const enrolled=await shareReleaseArtifactsV1(request,build,options);
  const approved=releaseArtifactIdentityV1(request.identity,"darwin",environment,vectors.machineA)!;
  expect(enrolled).toBe(approved);
  expect(enrolled).not.toBe(request.identity);
  expect((await readBuiltArtifactsManifestV1(base))?.identity).toBe(approved);
  expect(readMachineSigningFingerprintV1({home,platform:"darwin"})).toBe(vectors.machineA);
  expect(await shareReleaseArtifactsV1(request,build,options)).toBe(approved);
  expect(builds).toBe(1);

  writeBundle(vectors.machineB);
  await writeBuiltArtifactsManifestV1({...request,identity:approved});
  await shareReleaseArtifactsV1(request,build,options);
  expect(builds).toBe(2);
  expect(readFileSync(join(base,"repo-dispatch"),"utf8")).toBe(vectors.machineA);
 }finally{rmSync(area,{recursive:true,force:true});}
});
