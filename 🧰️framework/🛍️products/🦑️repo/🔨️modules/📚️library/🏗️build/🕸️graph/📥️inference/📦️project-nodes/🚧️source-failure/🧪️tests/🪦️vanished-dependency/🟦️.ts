/** 🪦️ Contract: a dependency path that vanishes under the read in a live tree (a peer created and deleted a package) is a concurrent change, never an unparseable source and never an unexpected failure of the service. The failure names the vanished path; a path whose nearest existing directory was written a moment ago is a replica that has not settled; a path that stays gone is a typed bilingual "dependency X of Y is missing" refusal; the facts survive the transport from the discovery farm and from the slice worker to the service.
 * @see ../../🟨️.mjs
 * @see ../../../../../📥️load/🧲️membership-follow/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{lstatSync,mkdirSync,readFileSync,readdirSync,realpathSync,rmSync,utimesSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{tmpdir}from"node:os";
import{ownerBoundaryFailureV1,ownerSourceFailureV1}from"../../🟨️.mjs";
import{refsFailureV1}from"../../../🟨️.mjs";
import{followedPathsV1}from"../../../../../📥️load/🧲️membership-follow/🟦️.ts";
import{ownerSourceOfV1,failureRefusalV1}from"../../../../../../🏡️resident/🏛️service/🧯️failure/🟨️.mjs";
import{errorMessageV1,errorOfMessageV1}from"../../../../../../🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🧵️process/🟨️.mjs";
import{renderBothV1}from"../../../../../../🏡️resident/📨️protocol/🎚️policy/🟨️.mjs";

const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const workspace=()=>{const root=realpathSync(require("node:fs").mkdtempSync(join(tmpdir(),"vd-")));roots.push(root);mkdirSync(join(root,"forms"),{recursive:true});writeFileSync(join(root,"forms/project.json"),"{}");mkdirSync(join(root,"norm/mutations/probe-a/pkg"),{recursive:true});writeFileSync(join(root,"norm/mutations/probe-a/pkg/Cargo.toml"),"x");return root;};
const aged=(path:string)=>{const old=new Date(Date.now()-3_600_000);utimesSync(path,old,old);};
const missing=(path:string)=>{try{lstatSync(path);}catch(error){return error as NodeJS.ErrnoException;}throw Error("must be missing");};
const scope=(root:string)=>({workspaceRoot:root,fallback:join(root,"forms/project.json"),implementationRoot:join(root,"tooling")});

test("a dependency package deleted mid-read is a replica that has not settled: the failure names the vanished path and the directory that lost it was written a moment ago",()=>{
 const root=workspace(),target=join(root,"norm/mutations/probe-a/pkg/Cargo.toml");aged(join(root,"forms/project.json"));
 rmSync(join(root,"norm/mutations/probe-a"),{recursive:true});
 const failure=ownerBoundaryFailureV1(missing(target),scope(root)) as any;
 expect(failure.code).toBe("BUILD_SOURCE_UNPARSEABLE");expect(failure.vanishedPath).toBe(target);expect(failure.replicaUnsettled).toBe(true);
 expect(followedPathsV1(root,failure)).toEqual([target]);
 expect(followedPathsV1(root,Object.assign(new Error("transport lost the cause"),{code:"BUILD_SOURCE_UNPARSEABLE",vanishedPath:target}))).toEqual([target]);
});

test("a path that stays gone for longer than the settle window is withheld, not unsettled, and still names the dependency",()=>{
 const root=workspace(),target=join(root,"norm/mutations/probe-a/pkg/Cargo.toml");aged(join(root,"forms/project.json"));
 rmSync(join(root,"norm/mutations/probe-a"),{recursive:true});aged(join(root,"norm/mutations"));aged(join(root,"norm"));aged(root);
 const failure=ownerBoundaryFailureV1(missing(target),scope(root)) as any;
 expect(failure.code).toBe("BUILD_SOURCE_UNPARSEABLE");expect(failure.vanishedPath).toBe(target);expect(failure.replicaUnsettled).toBeUndefined();
});

test("the other vanish races carry the same fact: ENOENT of a readdir, a readFile and a realpath, and ENOTDIR of a path below a file",()=>{
 const root=workspace(),gone=join(root,"norm/mutations/probe-a");rmSync(gone,{recursive:true});writeFileSync(join(root,"file.txt"),"x");
 const attempts:[string,()=>unknown][]=[["readdir",()=>readdirSync(gone)],["readFile",()=>readFileSync(join(gone,"pkg/Cargo.toml"))],["realpath",()=>realpathSync(join(gone,"pkg"))],["ENOTDIR",()=>readFileSync(join(root,"file.txt/below"))]];
 for(const[name,run]of attempts){
  let raised:any;try{run();}catch(error){raised=error;}
  expect(["ENOENT","ENOTDIR"],name).toContain(raised.code);
  if(name==="readdir"){expect(ownerSourceFailureV1(raised,scope(root)),"a listing is followed as a moved member, not withheld as a source").toBeUndefined();expect(followedPathsV1(root,raised),name).toEqual([raised.path]);continue;}
  const failure=ownerSourceFailureV1(raised,scope(root)) as any;
  expect(failure?.code,name).toBe("BUILD_SOURCE_UNPARSEABLE");
  if(typeof raised.path==="string")expect(failure.vanishedPath,name).toBe(raised.path);
  expect(followedPathsV1(root,failure).length,name).toBeGreaterThan(0);
 }
});

test("the facts survive the transport: the farm reply and the worker message carry the vanished path, the settle flag and the source to the service, which then names the dependency",()=>{
 const root=workspace(),target=join(root,"norm/mutations/probe-a/pkg/Cargo.toml");aged(join(root,"forms/project.json"));aged(join(root,"norm/mutations"));aged(join(root,"norm"));aged(root);rmSync(join(root,"norm/mutations/probe-a"),{recursive:true});aged(join(root,"norm/mutations"));
 const failure=ownerBoundaryFailureV1(missing(target),scope(root)) as any;
 const reply=refsFailureV1(failure,undefined) as any;expect(reply.unparseable).toMatchObject({vanishedPath:target});
 const carried=errorOfMessageV1(errorMessageV1(failure)) as any;
 expect(carried).toMatchObject({code:"BUILD_SOURCE_UNPARSEABLE",source:failure.source,sha256:failure.sha256,vanishedPath:target});
 const owned=ownerSourceOfV1(carried);expect(owned?.fields.dependency).toBe(target);
 const logged:string[]=[],refusal=failureRefusalV1(carried,{log:(event:string)=>logged.push(event),root,environment:{}} as never);
 expect(refusal.key).toBe(failure.replicaUnsettled===true?"host-graph-replica-unsettled":"host-graph-dependency-missing");
 const text=renderBothV1("host-graph-dependency-missing",{dependency:target,source:failure.source,message:"gone"}) as {en:string;de:string};
 expect(text.en).toContain("dependency "+target);expect(text.de).toContain("Abhängigkeit "+target);expect(text.en).not.toContain("unexpected");
 const flagged=errorOfMessageV1(errorMessageV1(Object.assign(failure,{replicaUnsettled:true,unresolvedImport:true,watched:[target]}))) as any;
 expect(flagged).toMatchObject({replicaUnsettled:true,unresolvedImport:true,watched:[target]});
 expect(failureRefusalV1(flagged,{log:()=>undefined,root,environment:{}} as never).key).toBe("host-graph-replica-unsettled");
});
