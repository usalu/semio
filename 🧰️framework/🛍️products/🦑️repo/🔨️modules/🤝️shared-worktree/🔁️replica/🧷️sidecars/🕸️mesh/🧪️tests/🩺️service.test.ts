/** 🩺️ Contract: the read-only gate verb `service` takes no argument and no request, reads only what `Policy.serviceReport` names through fixed programs with timeouts, parses launchd, systemd, codesign and TCC answers as the shared vectors say (played also by the Rust twin and the Python oracle) and answers a `GateService` record that the repository validator and python jsonschema both accept, with a typed error for every failing program.
 * @see ../🩺️service/🟨️.mjs
 * @see ./🧫️fixtures/🩺️service.json
 * @see ./🐍️oracle/🐍️.py */
import {afterEach,expect,setDefaultTimeout,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync,chmodSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshGateV1,meshGateVerdictV1,meshNoticeV1,meshPolicyV1,meshSchemaV1,meshServiceV1} from "../🟨️.mjs";
import {serviceLaunchdV1,serviceReportV1,serviceSignatureV1,serviceSystemdV1,serviceTccLinesV1,serviceTccPredicateV1,type ServicePolicyV1,type ServiceRunResultV1} from "../🩺️service/🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {testPythonV1} from "../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {STABLE_IDENTITY_POLICY_V1,classifyRequirementV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import {hostPathsV1} from "../../../../../📚️library/🏗️build/🏡️resident/🔐️consent/🏠️host/🟨️.mjs";
import {readTopologyV1,serverPartsV1,workerPartsV1} from "../../../../🗺️topology/🟦️.ts";
import client from "../../../../../📚️library/🏗️build/🚢️fleet-status/🕸️mesh/🧬️schema/🔣️.json" with {type:"json"};
import vectors from "./🧫️fixtures/🩺️service.json" with {type:"json"};
setDefaultTimeout(120_000);

const policy=meshPolicyV1.serviceReport as ServicePolicyV1,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-service-"));scratch.push(path);return path;};
const errors=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value);
const limited=(row:{maximumLines?:number;textCharacters?:number})=>({...policy,textCharacters:row.textCharacters??policy.textCharacters,tcc:{...policy.tcc,maximumLines:row.maximumLines??policy.tcc.maximumLines}});
const said=(stdout:string,status=0,stderr=""):ServiceRunResultV1=>({status,stdout,stderr});
const failed=(code:string):ServiceRunResultV1=>({status:null,stdout:"",stderr:"",error:Object.assign(Error(`spawnSync ${code}`),{code})});

test("the parsers give every case of the shared vectors",()=>{
 expect(errors("ServiceFixture",vectors)).toEqual([]);
 for(const row of vectors.launchd)expect(serviceLaunchdV1(row.text,policy),row.name).toEqual(row.expected);
 for(const row of vectors.systemd)expect(serviceSystemdV1(row.text,policy),row.name).toEqual(row.expected);
 for(const row of vectors.codesign)expect(serviceSignatureV1(row.text,policy),row.name).toEqual(row.expected as never);
 for(const row of vectors.tcc)expect(serviceTccLinesV1(row.text,limited(row)),row.name).toEqual(row.expected);
 expect(serviceTccPredicateV1(policy)).toBe(vectors.predicate);
});

test("the signature classes are those of the stable identity of the consent for every requirement of the vectors",()=>{
 for(const row of vectors.codesign){
  const requirement=row.text.split(/\r?\n/u).find(line=>/^#?\s*designated => /u.test(line))??row.text;
  expect(classifyRequirementV1(requirement) as string,row.name).toBe(row.expected.class);
 }
});

test("everything the verb reads is fixed in the schema and equals what the topology installs and the consent host signs",()=>{
 const topology=readTopologyV1(),agents=topology.groups.flatMap(group=>[...Object.values(workerPartsV1(topology,group.id,"macos")),...group.server.platform==="macos"?Object.values(serverPartsV1(topology,group.id)):[]]).join("\n"),units=topology.groups.flatMap(group=>Object.values(workerPartsV1(topology,group.id,"linux"))).join("\n");
 expect(new Set(policy.launchd.labels)).toEqual(new Set([...new Set([...agents.matchAll(/\/Library\/LaunchAgents\/([a-z.-]+)\.plist/gu)].map(match=>match[1]!)),meshPolicyV1.service.macos]));
 expect(new Set(policy.systemd.units)).toEqual(new Set([...new Set([...units.matchAll(/\/systemd\/user\/([a-z.-]+\.service)/gu)].map(match=>match[1]!)),meshPolicyV1.service.linux]));
 const home=temporary(),paths=hostPathsV1(home);
 expect(policy.codesign.binaries.map(row=>join(home,...row.path))).toEqual([paths.app,paths.executable]);
 expect(policy.identifiers).toEqual(Object.values(STABLE_IDENTITY_POLICY_V1.identifiers));
 expect(policy.tcc.maximumLines).toBe(meshSchemaV1.definitions.ServiceTcc.properties.lines.maxItems);
 expect(policy.textCharacters).toBe(meshSchemaV1.definitions.ServiceUnit.properties.program.maxLength);
 expect(policy.errorCharacters).toBe(meshSchemaV1.definitions.ServiceError.properties.text.maxLength);
 expect(policy.launchd.labels.length*policy.launchd.timeoutMilliseconds+policy.codesign.binaries.length*policy.codesign.timeoutMilliseconds+policy.tcc.timeoutMilliseconds).toBeLessThan(client.definitions.Policy.const.callTimeoutSeconds*1000);
 expect(policy.systemd.units.length*policy.systemd.timeoutMilliseconds).toBeLessThan(client.definitions.Policy.const.callTimeoutSeconds*1000);
});

test("the verb takes no argument and no request: any word after it is refused before anything runs, in English and German",async()=>{
 expect(meshPolicyV1.verbs.service).toEqual({enabled:true,arguments:"none"});
 expect(meshSchemaV1.definitions.Verb.enum).toContain("service");
 for(const command of ["service x","service tech.semio.fleet.replica","service /etc/passwd","service --input={}","service -","service service"])expect(meshGateVerdictV1(command),command).toEqual({ok:false,verb:"service",reason:"argument-invalid"});
 const directory=temporary(),refused=await meshGateV1("g1-peer","service /etc/passwd",directory,"macos");
 expect(refused.status).toBe(77);
 expect(refused.answer).toMatchObject({ok:false,reason:"argument-invalid"});
 const notice=(refused.answer as {notice:{en:string;de:string}}).notice;
 expect(notice.en).toContain(meshNoticeV1("reason.argument-invalid").en);expect(notice.de).toContain(meshNoticeV1("reason.argument-invalid").de);
});

test("macOS: every program is fixed with its timeout, an unknown job is unloaded, and a failing program gives a typed error in its part only",()=>{
 const home=temporary(),calls:string[][]=[],paths=hostPathsV1(home);
 mkdirSync(join(paths.app,"Contents","MacOS"),{recursive:true});writeFileSync(paths.executable,"");chmodSync(paths.executable,0o755);
 const answers=new Map<string,ServiceRunResultV1>([
  ["tech.semio.fleet.replica",said(vectors.launchd[0]!.text)],["tech.semio.fleet.relay",said("",113,vectors.launchd[3]!.text)],["tech.semio.fleet.compact",said(vectors.launchd[1]!.text)],["tech.semio.fleet.mesh",failed("ETIMEDOUT")],["tech.semio.fleet.worker-status",said("",5,"Bad request.\n")],
  [paths.app,said(vectors.codesign[0]!.text)],[paths.executable,failed("ENOENT")],
 ]);
 const run=(program:string,args:string[],timeout:number,environment?:NodeJS.ProcessEnv)=>{
  calls.push([program,...args,String(timeout)]);expect(environment).toBe(process.env);
  if(program===policy.tcc.program)return said(`${vectors.tcc[0]!.text}`);
  return answers.get(args.at(-1)!.split("/").at(-1)!)??answers.get(args.at(-1)!)!;
 };
 const record=serviceReportV1({platform:"macos",policy,home,uid:501,nowMs:1_800_000_000_000,run,environment:process.env});
 expect(errors("GateService",record)).toEqual([]);
 expect(calls).toEqual([
  ...policy.launchd.labels.map(label=>[policy.launchd.program,"print",`gui/501/${label}`,String(policy.launchd.timeoutMilliseconds)]),
  [policy.codesign.program,"-d","-vvv","-r-",paths.app,String(policy.codesign.timeoutMilliseconds)],[policy.codesign.program,"-d","-vvv","-r-",paths.executable,String(policy.codesign.timeoutMilliseconds)],
  [policy.tcc.program,"show","--last",policy.tcc.window,"--style","compact","--predicate",vectors.predicate,String(policy.tcc.timeoutMilliseconds)],
 ]);
 const unit=Object.fromEntries(record.units!.map(row=>[row.label,row]));
 expect(unit["tech.semio.fleet.replica"]).toEqual({label:"tech.semio.fleet.replica",...vectors.launchd[0]!.expected,error:null});
 expect(unit["tech.semio.fleet.relay"]).toEqual({label:"tech.semio.fleet.relay",loaded:false,state:null,pid:null,lastExitCode:null,runs:null,program:null,error:null});
 expect(unit["tech.semio.fleet.mesh"]!.error).toMatchObject({reason:"timeout",exitCode:null});
 expect(unit["tech.semio.fleet.worker-status"]!.error).toEqual({reason:"exit",exitCode:5,text:"Bad request."});
 expect(record.binaries).toEqual([
  {name:"host-app",present:true,kind:"directory",mode:record.binaries![0]!.mode,signature:vectors.codesign[0]!.expected,error:null},
  {name:"host-executable",present:true,kind:"file",mode:"0755",signature:null,error:{reason:"spawn",exitCode:null,text:"spawnSync ENOENT"}},
 ] as never);
 expect(record.tcc).toEqual({predicate:vectors.predicate,window:policy.tcc.window,...vectors.tcc[0]!.expected,error:null});
 const bare=serviceReportV1({platform:"macos",policy,home:temporary(),uid:501,nowMs:1,run:(program)=>program===policy.tcc.program?failed("ENOBUFS"):said("code object is not signed at all",1),environment:process.env});
 expect(errors("GateService",bare)).toEqual([]);
 expect(bare.binaries!.map(row=>[row.present,row.kind,row.mode,row.signature])).toEqual([[false,null,null,null],[false,null,null,null]]);
 expect(bare.tcc).toMatchObject({lines:[],truncated:false,error:{reason:"overflow"}});
});

test("Linux reads the systemd user units through the user bus and nothing else, Windows answers the record with every part empty",()=>{
 const calls:string[][]=[],run=(program:string,args:string[])=>{calls.push([program,...args]);return args[2]==="semio-fleet-mesh.service"?said(vectors.systemd[0]!.text):said(vectors.systemd[2]!.text);};
 const linux=serviceReportV1({platform:"linux",policy,home:"/home/worker",uid:1000,nowMs:1,run,environment:{XDG_RUNTIME_DIR:"/run/user/1000"}});
 expect(errors("GateService",linux)).toEqual([]);
 expect(calls).toEqual(policy.systemd.units.map(unit=>[policy.systemd.program,"--user","show",unit,`--property=${policy.systemd.properties.join(",")}`]));
 expect(linux.units).toEqual([{label:"semio-fleet-mesh.service",...vectors.systemd[0]!.expected,error:null},{label:"semio-fleet-worker-status.service",...vectors.systemd[2]!.expected,error:null}]);
 expect([linux.binaries,linux.tcc]).toEqual([null,null]);
 const lonely=meshServiceV1("linux",1,{run:()=>{throw Error("never spawned");},environment:undefined});
 expect(errors("GateService",lonely)).toEqual([]);
 expect(lonely.units!.every(row=>row.error?.reason==="no-user-manager"&&row.loaded===null)).toBe(true);
 const windows=meshServiceV1("windows",1,{run:()=>{throw Error("never spawned");}});
 expect(windows).toEqual({version:1,platform:"windows",wallMs:1,units:null,binaries:null,tcc:null});
 expect(errors("GateService",windows)).toEqual([]);
});

test("the gate answers the record of this machine as `service` without a crash, whatever its tools say",async()=>{
 const directory=temporary(),answer=await meshGateV1("g1-peer","service",directory);
 expect(answer.status).toBe(0);
 const result=(answer.answer as {ok:boolean;verb:string;result:unknown});
 expect([result.ok,result.verb]).toEqual([true,"service"]);
 expect(errors("GateService",result.result)).toEqual([]);
});

test("python jsonschema, an independent validator, accepts the records and the vectors and refuses broken ones as the repository validator does",()=>{
 const python=[testPythonV1(),Bun.which("python3")].find((candidate):candidate is string=>typeof candidate==="string"&&Bun.spawnSync([candidate,"-c","import jsonschema"]).exitCode===0);
 if(python===undefined){console.log("[skip] python jsonschema is not installed; the repository validator alone checked the records");return;}
 const home=temporary(),run=(program:string,args:string[])=>program===policy.tcc.program?said(vectors.tcc[0]!.text):program===policy.codesign.program?said(vectors.codesign[1]!.text):said(vectors.launchd[0]!.text);
 const records:[string,unknown][]=[["ServiceFixture",vectors],["GateService",serviceReportV1({platform:"macos",policy,home,uid:501,nowMs:1,run,environment:process.env})],["GateService",meshServiceV1("windows",1)],["GateService",meshServiceV1("linux",1,{environment:undefined})],
  ["GateService",{version:1,platform:"macos",wallMs:1,units:null,binaries:null,tcc:null,extra:1}],["ServiceUnit",{label:"x",loaded:true,state:null,pid:0,lastExitCode:null,runs:null,program:null,error:null}],["ServiceSignature",{identifier:null,team:null,adhoc:false,cdhash:"XYZ",class:"stable"}],["ServiceError",{reason:"crash",exitCode:null,text:""}],["ServiceTccLine",{at:"yesterday",type:"Df",process:"tccd",pid:1,text:""}]];
 const code="import json,sys,jsonschema\ndoc=json.load(open(sys.argv[1],encoding='utf-8'))\nout=[jsonschema.Draft7Validator({'$ref':'#/definitions/'+name,'definitions':doc['definitions']}).is_valid(value) for name,value in json.load(sys.stdin)]\nprint(json.dumps(out))";
 const done=Bun.spawnSync([python,"-I","-c",code,join(import.meta.dir,"..","🧬️schema","🔣️.json")],{stdin:Buffer.from(JSON.stringify(records))});
 expect(done.exitCode,done.stderr.toString()).toBe(0);
 const theirs=JSON.parse(done.stdout.toString()) as boolean[];
 expect(theirs).toEqual(records.map(([name,value])=>errors(name,value).length===0));
 expect(theirs).toEqual([true,true,true,true,false,false,false,false,false]);
});
