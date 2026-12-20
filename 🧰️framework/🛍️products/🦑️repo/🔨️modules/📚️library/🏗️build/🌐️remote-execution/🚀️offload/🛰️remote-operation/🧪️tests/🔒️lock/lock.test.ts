/** 🔒️ Contract: before a remote `cargo build` is pinned the requester brings the workspace `Cargo.lock` up to date with the live tree through the path-only refresh, so a path crate that appeared since the lock was written never makes a worker fail `--locked`; operations and arguments without a checkout workspace are left alone, a lock that cannot be made current refuses the request, and the default step runs the launcher (never the raw compiler ingress).
 * @see ../../📌️pins/🔒️lock/🟦️.ts */
import{mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{expect,test}from"bun:test";
import{remoteLockEnsureWithV1,remoteWorkspaceLockCurrentV1}from"../../📌️pins/🔒️lock/🟦️.ts";

const signal=new AbortController().signal;

test("only a declared operation with a checkout workspace asks the ensure step, with the manifest of that workspace and the offline grant",async()=>{
 const calls:{manifest:string;environment:Record<string,string|undefined>}[]=[];
 const ensure=async(input:{manifest:string;environment:Record<string,string|undefined>})=>{calls.push(input);return"refreshed" as const;};
 expect(await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws/leaf/"]},{A:"1"},signal,ensure as never)).toEqual({kind:"refreshed"});
 expect(calls[0]!.manifest).toBe("ws/leaf/Cargo.toml");expect(calls.length).toBe(1);
 for(const [operation,args] of [["cargo check",{workspace:["ws"]}],["run",{task:["x"]}],["cargo build",{}],["cargo build",{workspace:["../out"]}],["cargo build",{workspace:["a","b"]}]] as const)expect(await remoteWorkspaceLockCurrentV1("/c",operation,args,{},signal,ensure as never)).toEqual({kind:"none"});
 expect(calls.length).toBe(1);
 expect(await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,(async()=>"current") as never)).toEqual({kind:"current"});
});

test("a lock that cannot be made current is refused with the reason in both languages, an abort is not swallowed",async()=>{
 const refusal=Object.assign(Error("no"),{texts:{en:"would change a registry package",de:"würde ein Registry-Paket ändern"}});
 const refused=await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,(async()=>{throw refusal;}) as never);
 expect(refused.kind).toBe("refused");expect((refused as {detail:string}).detail).toContain("registry");expect((refused as {detail:string}).detail).toContain("Registry");
 expect((await remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},signal,(async()=>{throw Error("boom");}) as never)).kind).toBe("refused");
 const stop=new AbortController();stop.abort(new Error("stop"));
 await expect(remoteWorkspaceLockCurrentV1("/c","cargo build",{workspace:["ws"]},{},stop.signal,(async()=>{throw Error("boom");}) as never)).rejects.toThrow("stop");
});

test("the default ensure step runs the launcher without --locked and without the raw ingress, and reads the outcome from the lock digest",async()=>{
 const root=mkdtempSync(join(tmpdir(),"lock-"));
 try{
  mkdirSync(join(root,"ws"),{recursive:true});writeFileSync(join(root,"ws/Cargo.lock"),"version = 4\n");
  const calls:{program:string;args:readonly string[];cwd:string;offline:string|undefined}[]=[];
  const make=(write:string|undefined,status:number|null=0,stderr="")=>remoteLockEnsureWithV1(async(program,args,input)=>{calls.push({program,args,cwd:input.cwd,offline:input.environment.CARGO_NET_OFFLINE});if(write!==undefined)writeFileSync(join(root,"ws/Cargo.lock"),write);return{status,stderr};});
  const input={root,manifest:"ws/Cargo.toml",environment:{SEMIO_REPO_BINARY:"/bin/repo"},signal};
  expect(await make(undefined)(input)).toBe("current");
  expect(await make("version = 4\n[[package]]\nname = \"b\"\n")(input)).toBe("refreshed");
  expect(await make(undefined)(input)).toBe("current");
  const call=calls[0]!;
  expect(call.program).toBe("/bin/repo");expect(call.args.slice(0,4)).toEqual(["cargo","--store=shared","--configuration=prototype","--"]);
  expect(call.args).toContain("metadata");expect(call.args).toContain("--offline");expect(call.args.join(" ")).not.toContain("--locked");
  expect(call.args.at(-1)).toBe(join(root,"ws/Cargo.toml"));expect(call.cwd).toBe(root);expect(call.offline).toBe("true");
  await expect(make(undefined,101,"error: first\nerror: lock needs a registry row\n")(input)).rejects.toThrow("lock needs a registry row");
  await expect(make(undefined,null,"")(input)).rejects.toThrow("interrupted");
  expect((await remoteWorkspaceLockCurrentV1(root,"cargo build",{workspace:["ws"]},input.environment,signal,make(undefined,2,"error: no"))).kind).toBe("refused");
 }finally{rmSync(root,{recursive:true,force:true});}
});
