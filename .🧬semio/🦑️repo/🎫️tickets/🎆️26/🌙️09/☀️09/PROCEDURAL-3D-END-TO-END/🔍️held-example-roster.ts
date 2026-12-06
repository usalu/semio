import {createHash} from "node:crypto";
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join,relative} from "node:path";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,readCheckoutSnapshotRowsV1,requireCheckoutSnapshotRootV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {EXAMPLE_FIXTURE_PATH,EXAMPLES_RELATIVE} from "./🐍️example-fixtures.mjs";
import {exactExampleRoster,validExampleFixture} from "./🔍️example-roster.mjs";
import {ORACLES,loadExampleOracles} from "./🐍️example-oracle.mjs";

/** 🔐️ Binds the example oracle to the exact held checkout and its ledger. */
export async function requireHeldExampleRoster(workspace:string,digest:string,state?:string,catalogName:"🚀️playgrounds.json"|"🎠️playgrounds.json"="🚀️playgrounds.json"):Promise<void>{
 if(!/^[a-f0-9]{64}$/u.test(digest))throw Error("Exact held cut digest required");
 if(catalogName!=="🚀️playgrounds.json"&&catalogName!=="🎠️playgrounds.json")throw Error("Exact held catalog projection required");
 const root=join(checkoutSnapshotBaseV1(workspace,state),checkoutSnapshotIdV1(digest));
 const proof=await requireCheckoutSnapshotRootV1(root,workspace);if(proof.digest!==digest)throw Error("Held cut digest differs from its lease");
 const rows=await readCheckoutSnapshotRowsV1(root),read=(path:string)=>{
  const name=relative(workspace,path).replaceAll("\\","/"),expected=rows.get(name);if(!expected)throw Error("Held cut member absent: "+name);
  const bytes=readFileSync(join(root,name));if(createHash("sha256").update(bytes).digest("hex")!==expected)throw Error("Held cut member changed: "+name);return bytes;
 };
 const catalog=JSON.parse(read(join(workspace,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated",catalogName)).toString("utf8"));
 const matches=Array.isArray(catalog)?catalog.filter((row:any)=>row?.variant==="generation3d"):[];if(matches.length!==1)throw Error("Exact held cut catalog row required");
 const authored=matches[0].examples,exampleRelative=EXAMPLES_RELATIVE,directory=join(root,exampleRelative),fixtures:string[]=[];
 for(const entry of readdirSync(directory)){
  const member=join(workspace,exampleRelative,entry,EXAMPLE_FIXTURE_PATH),path=join(root,relative(workspace,member));
  const selected=Array.isArray(authored)&&authored.some((id:unknown)=>typeof id==="string"&&entry.endsWith(id));
  if(!existsSync(path)){if(selected)throw Error("Held cut fixture missing: "+entry);continue;}
  const bytes=read(member),row=JSON.parse(bytes.toString("utf8"));if(!validExampleFixture(row)||!entry.endsWith(row.example))throw Error("Malformed held cut fixture: "+entry);
  const live=readFileSync(member);if(!bytes.equals(live))throw Error("Oracle fixture differs from held cut: "+entry);fixtures.push(row.example);
 }
 if(!exactExampleRoster(authored,fixtures)||!exactExampleRoster(authored,Object.keys(ORACLES))||JSON.stringify(loadExampleOracles(join(workspace,exampleRelative)))!==JSON.stringify(ORACLES))throw Error("Held catalog and fresh oracle differ");
 const again=await requireCheckoutSnapshotRootV1(root,workspace);if(again.digest!==digest)throw Error("Held cut changed during roster check");
}
