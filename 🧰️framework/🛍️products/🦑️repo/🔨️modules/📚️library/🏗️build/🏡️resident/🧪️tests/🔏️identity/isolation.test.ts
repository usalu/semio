import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {classifyRequirementV1,requirementV1,signStableIdentityV1,signatureClassV1} from "../../🔐️consent/🔏️identity/🟨️.mjs";
import rows from "./isolation.json" with {type:"json"};

test("inspection and disabled signing do not require a machine identity owner",async()=>{
 const db=new Database(":memory:");let calls=0;
 try{
  expect(classifyRequirementV1('designated => identifier "semio.repo"')).toBe("unknown");
  expect(()=>requirementV1("repo","a".repeat(40))).toThrow("Complete machine signing policy required");
  expect(classifyRequirementV1('designated => identifier "semio.repo" and certificate leaf = H"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"')).toBe("certificate");
  expect(signatureClassV1(process.execPath,{platform:"darwin",run:(_file:string,args:string[])=>{calls++;expect(args).toEqual(["-d","-r-",process.execPath]);return {status:0,output:'designated => cdhash H"aa"'};}})).toBe("cdhash");
  for(const row of rows){const result=await signStableIdentityV1("/not-used",{platform:row.platform,environment:{SEMIO_REPO_SIGNING:row.mode},run:()=>{throw Error("unexpected system call")}});const oracle=db.query("SELECT CASE WHEN ?1<>'darwin' OR ?2='off' THEN 'unsupported' ELSE 'failed' END AS state").get(row.platform,row.mode) as {state:string};expect(result.state,row.id).toBe(row.state);expect(result.state,row.id).toBe(oracle.state);}
  expect(calls).toBe(1);
 }finally{db.close();}
});
