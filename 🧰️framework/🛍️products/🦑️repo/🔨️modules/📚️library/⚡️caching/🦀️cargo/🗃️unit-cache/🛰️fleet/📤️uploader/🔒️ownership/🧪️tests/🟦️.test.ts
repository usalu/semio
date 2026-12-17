import {expect,test} from "bun:test";
import {rustUnitUploaderClaimNameV1} from "../🟦️.ts";
import rows from "./🔣️.json" with {type:"json"};
test("host claim names match the neutral identity vectors",()=>{for(const row of rows)expect(rustUnitUploaderClaimNameV1(row.image,row.root)).toBe(row.name);});

test("host claim excludes another drainer without opening the unit image",async()=>{
 if(process.platform!=="darwin")return;
 const {mkdtempSync,mkdirSync,realpathSync,existsSync,rmSync}=await import("node:fs"),{tmpdir}=await import("node:os"),{join,relative,isAbsolute}=await import("node:path");
 const {machinePathV1}=await import("../../../../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts"),{tryClaimV1,claimHeldV1}=await import("../../../../🔒️lock/🟦️.ts"),budget=(await import("../../../../../../💾️storage/🔒️enforcement/📦️budget/🔣️policy.json",{with:{type:"json"}})).default,{rustUnitUploaderClaimLocationV1,rustUnitUploaderExpectedRootV1}=await import("../🟦️.ts");
 const workspace=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir(),"claim-")));
 try{
  const control=machinePathV1(workspace,".cache/b/c"),child=relative(workspace,control);if(child===".."||child.startsWith("../")||isAbsolute(child))throw Error("Private workspace required");
  mkdirSync(control,{recursive:true});const image=machinePathV1(workspace,budget.partitions.rust.directory),root=join(image,"m","u"),location=rustUnitUploaderClaimLocationV1(workspace,root);
  expect(rustUnitUploaderExpectedRootV1(workspace)).toBe(root);expect(location.directory).toBe(control);expect(existsSync(root)).toBe(false);expect(()=>rustUnitUploaderClaimLocationV1(workspace,join(image,"m","other"))).toThrow();
  const first=tryClaimV1(location.directory,location.name);expect(first).toBeDefined();
  try{expect(claimHeldV1(location.directory,location.name)).toBe(true);expect(tryClaimV1(location.directory,location.name)).toBeUndefined();
   if(process.platform!=="win32"){const child=Bun.spawnSync(["python3","-c","import os,sys; p=sys.argv[1];\ntry: os.close(os.open(p,os.O_CREAT|os.O_EXCL|os.O_WRONLY,0o600)); sys.exit(1)\nexcept FileExistsError: sys.exit(0)",first!.path]);expect(child.exitCode).toBe(0);}
  }finally{first?.release();}
  expect(claimHeldV1(location.directory,location.name)).toBe(false);
  const lockModule=new URL("../../../../🔒️lock/🟦️.ts",import.meta.url).href,program="const m=await import("+JSON.stringify(lockModule)+");if(!m.tryClaimV1("+JSON.stringify(location.directory)+","+JSON.stringify(location.name)+"))process.exit(1);";
  const prior=Bun.spawnSync([process.execPath,"-e",program]);expect(prior.exitCode).toBe(0);
  const {utimesSync}=await import("node:fs"),old=new Date(Date.now()-10000),path=join(location.directory,location.name+".lock");utimesSync(path,old,old);
  const successor=tryClaimV1(location.directory,location.name);expect(successor).toBeDefined();successor?.release();expect(existsSync(root)).toBe(false);
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
