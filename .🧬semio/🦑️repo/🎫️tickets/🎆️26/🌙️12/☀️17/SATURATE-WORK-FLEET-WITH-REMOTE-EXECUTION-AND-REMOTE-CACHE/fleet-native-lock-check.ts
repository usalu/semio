/** 🔒️ Runs the lock check of `repo limits` over every lock-owning workspace of the live tree (read only, no cargo) and prints the failing ones with their finding codes. */
import {posix,join} from "node:path";
const root=process.cwd();
const {cargoLockOwnerManifestsV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts"));
const {lockCheckV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔒️lock/🟦️.ts"));
const {stageLockMembersV1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock/🫧️owners/🟦️.ts"));
const owners:string[]=cargoLockOwnerManifestsV1(root),rows:any[]=[];
for(const manifest of owners){
 const directory=posix.dirname(manifest);
 const value=Bun.TOML.parse(await Bun.file(join(root,manifest)).text()) as any;
 const findings=lockCheckV1(root,stageLockMembersV1(root,directory,value)).filter((f:any)=>f.detail.lock===posix.join(directory,"Cargo.lock"));
 if(findings.length)rows.push({directory,findings:findings.map((f:any)=>({code:f.code,item:f.item,file:f.file,detail:f.detail}))});
}
console.log(JSON.stringify({total:owners.length,failing:rows.length,rows}));
