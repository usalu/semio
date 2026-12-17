/** 🧪️ The binary resolution of the mesh: candidate order of the system and the pinned user-level OpenSSH, the repo tool system as the source of the pinned directory, the provisioning start when no sshd exists, the ACL restriction and the Windows sshd configuration; the cases are the language-agnostic fixture also played by the Rust twin and the Python oracle.
 * @see ./🧫️fixtures/🧰️binaries.json
 */
import {afterEach,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {meshPolicyV1,meshSchemaV1} from "../🟨️.mjs";
import {meshAclArgumentsV1,meshBinaryCandidatesV1,meshBinaryV1 as meshBinaryResolveV1,meshEnsureToolV1,meshHardenWindowsV1,meshManagedDirectoryReadV1,meshManagedDirectoryV1,meshRepoCandidatesV1,meshSshdConfigV1 as meshSshdConfigWindowsV1} from "../🟨️.mjs";
import {compileJsonSchemaSubset} from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

const here=import.meta.dir,scratch:string[]=[];
afterEach(()=>{for(const path of scratch.splice(0))rmSync(path,{recursive:true,force:true});});
const temporary=()=>{const path=mkdtempSync(join(tmpdir(),"semio-mesh-"));scratch.push(path);return path;};
const validate=(definition:string,value:unknown)=>compileJsonSchemaSubset({$ref:`#/definitions/${definition}`},meshSchemaV1).validate(value).length===0;

const binaries=JSON.parse(readFileSync(join(here,"🧫️fixtures","🧰️binaries.json"),"utf8")),validateBinaries=(value:unknown)=>validate("BinaryFixture",value);

test("the binary fixture is valid against the schema and the candidate order, the tool listing, the places of the repo command and the ACL arguments give its expectations",()=>{
 expect(validateBinaries(binaries)).toBe(true);
 for(const row of binaries.candidates)expect(meshBinaryCandidatesV1(row.kind,row.platform,row.managedDirectory)).toEqual(row.expected);
 for(const row of binaries.managedDirectory)expect(meshManagedDirectoryV1(row.listing)).toBe(row.expected);
 for(const row of binaries.repoCandidates)expect(meshRepoCandidatesV1(row.platform,row.environment,meshPolicyV1,row.entryDirectory)).toEqual(row.expected);
 for(const row of binaries.acl)expect(meshAclArgumentsV1(row.file,row.user)).toEqual(row.expected);
});

test("the windows sshd configuration names its files with forward slashes, restricts nothing to PAM and keeps StrictModes off for the user-level sshd",()=>{
 const config=meshSshdConfigWindowsV1({...binaries.sshdConfig.input,platform:binaries.sshdConfig.platform});
 for(const line of binaries.sshdConfig.lines)expect(config.split("\n")).toContain(line);
 for(const line of binaries.sshdConfig.absent)expect(config.split("\n")).not.toContain(line);
 expect(config).not.toContain("\\");
});

test("the system binary wins over the pinned one and the tool system is asked only when no system binary exists on a platform that has a pinned one",()=>{
 let asked=0;const managed=()=>{asked++;return null;};
 expect(meshBinaryResolveV1("sshd","linux",managed)).toBe(meshBinaryCandidatesV1("sshd","linux").find(file=>existsSync(file)));
 expect(asked).toBe(0);
 if(process.platform!=="win32"){expect(meshBinaryResolveV1("sshd","windows",managed)).toBeUndefined();expect(asked).toBe(1);}
 const directory=temporary();
 expect(meshBinaryCandidatesV1("sshd","windows",directory).slice(0,-1)).toEqual(meshPolicyV1.binaries.sshd.windows);
 expect(meshBinaryCandidatesV1("sshd","windows",directory).at(-1)).toBe(`${directory}\\sshd.exe`);
});

test("the pinned OpenSSH is read from the listing of the repo tool system through the repo command found first, and a failing or absent listing gives none",()=>{
 const home=temporary(),repo=join(home,".local","bin","repo"),policy={...meshPolicyV1,managed:{...meshPolicyV1.managed,executables:{...meshPolicyV1.managed.executables,sshd:{linux:"sshd"}}}};
 mkdirSync(join(home,".local","bin"),{recursive:true});writeFileSync(repo,"");
 const calls:string[][]=[],listing=JSON.stringify({data:[{id:"openssh",command:"/tools/openssh/ssh.exe"}]});
 const execute=(command:string,args:string[])=>{calls.push([command,...args]);return {status:0,stdout:listing};};
 expect(meshManagedDirectoryReadV1("linux",{policy,environment:{HOME:home},execute:execute as never})).toBe("/tools/openssh");
 expect(calls).toEqual([[repo,"tools","list","--json"]]);
 expect(meshManagedDirectoryReadV1("linux",{policy,environment:{HOME:home},execute:(()=>({status:1,stdout:""})) as never})).toBeNull();
 expect(meshManagedDirectoryReadV1("linux",{policy,environment:{HOME:home},execute:(()=>({status:0,stdout:"not json"})) as never})).toBeNull();
 expect(meshManagedDirectoryReadV1("macos",{environment:{HOME:home},execute:execute as never})).toBeNull();
 expect(calls.length).toBe(1);
});

test("a machine without any sshd starts the provisioning of the pinned OpenSSH once per retry period, a machine whose platform has none starts nothing",()=>{
 const directory=temporary(),started:string[][]=[],ports={repo:()=>"/home/u/.local/bin/repo",start:(command:string,args:readonly string[],cwd:string|undefined)=>{started.push([command,...args,String(cwd)]);}};
 const first=meshEnsureToolV1({directory,platform:"windows",nowMs:1_000,worktree:"/w",ports});
 expect(first?.key).toBe("mesh.tool-provisioning");expect(first?.en).toContain("repo tools setup openssh");expect(first?.de).toContain("Benutzerebene");
 expect(started).toEqual([["/home/u/.local/bin/repo","tools","setup","openssh","/w"]]);
 expect(meshEnsureToolV1({directory,platform:"windows",nowMs:1_000+meshPolicyV1.managed.retryMilliseconds-1,worktree:"/w",ports})).toBeUndefined();
 expect(meshEnsureToolV1({directory,platform:"windows",nowMs:1_000+meshPolicyV1.managed.retryMilliseconds,worktree:"/w",ports})?.key).toBe("mesh.tool-provisioning");
 expect(started.length).toBe(2);
 expect(meshEnsureToolV1({directory:temporary(),platform:"linux",ports})).toBeUndefined();expect(meshEnsureToolV1({directory:temporary(),platform:"macos",ports})).toBeUndefined();
 const missing=meshEnsureToolV1({directory:temporary(),platform:"windows",nowMs:5,ports:{repo:()=>undefined,start:()=>{throw Error("must not start");}}});
 expect(missing?.key).toBe("mesh.tool-unavailable");expect(validate("Notice",missing)).toBe(true);
});

test("key and configuration files of a windows account are restricted with icacls once per state of the files and failures are typed notices",()=>{
 const directory=temporary();writeFileSync(join(directory,"ssh_host_ed25519_key"),"k");writeFileSync(join(directory,"authorized_keys"),"a");
 const calls:string[][]=[],execute=(command:string,args:string[])=>{calls.push([command,...args]);return {status:0,stdout:"",stderr:""};};
 const files=["ssh_host_ed25519_key","authorized_keys","absent"];
 expect(meshHardenWindowsV1(directory,files,"worker","windows",execute)).toEqual([]);
 expect(calls.map(call=>call.slice(0,1).concat(call.slice(2)))).toEqual([["icacls","/inheritance:r","/grant:r","worker:(F)","/grant:r","*S-1-5-18:(F)"],["icacls","/inheritance:r","/grant:r","worker:(F)","/grant:r","*S-1-5-18:(F)"]]);
 meshHardenWindowsV1(directory,files,"worker","windows",execute);expect(calls.length).toBe(2);
 expect(meshHardenWindowsV1(directory,files,"worker","linux",execute)).toEqual([]);expect(calls.length).toBe(2);
 writeFileSync(join(directory,"authorized_keys"),"changed");
 const failed=meshHardenWindowsV1(directory,files,"worker","windows",()=>({status:5,stdout:"",stderr:"Access is denied"}));
 expect(failed.map(row=>row.key)).toEqual(["mesh.acl-failed"]);expect(failed[0].en).toContain("Access is denied");
});

test("the pinned OpenSSH entry of the tool system names the Windows archives and the registry and the setup table agree on it",()=>{
 const pins=JSON.parse(readFileSync(join(here,"..","..","..","..","..","..","..","..","🔨️modules","🏃️process","🏗️build","🧰️toolchains","🔣️.json"),"utf8")).openssh;
 expect(meshPolicyV1.managed.setupCommand).toEqual(["tools","setup",meshPolicyV1.managed.tool]);
 expect(pins.distributions.map((row:{host:string})=>row.host)).toEqual(["win32-arm64","win32-x64"]);
 for(const row of pins.distributions)for(const kind of ["sshd","ssh","keygen"])expect(row.binaries).toContain(meshPolicyV1.managed.executables[kind].windows);
});

test("the python oracle plays the fixtures without a mismatch",()=>{
 const run=spawnSync(process.env.SEMIO_PYTHON??"python3",["-I",join(here,"🐍️oracle","🐍️.py")],{encoding:"utf8"});
 expect(run.stdout).toMatch(/^[1-9][0-9]* checks, 0 mismatches\n$/);
 expect(run.status).toBe(0);
});
