import {classifyWardenSubjectsV1,unadmittedWardenRootsV1} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🟦️.ts";
import {REPO_LIGHT_WARDEN_DOORS_V1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/🛡️warden/🟦️.ts";
const row=(pid:number,parent:number,command:string)=>({pid,parent,group:pid,memoryKilobytes:30000,stopped:false,elapsedSeconds:5,start:"Sun Nov 29 15:30:00 2026",command});
for(const [name,child] of [["rustup","/Users/ueli/.cargo/bin/rustup which cargo"],["bun","/Users/ueli/Library/Caches/semio/runtimes/bun/x/bun -e 1"],["cargo-proxy","/Users/ueli/.cargo/bin/cargo --version"]] as const){
 const rows=[row(1,0,"/sbin/launchd"),row(10,1,"/g/repo tools exec --light "+name+" -- x"),row(11,10,child)];
 const subs=classifyWardenSubjectsV1(rows as any);
 console.log(name,subs.map(s=>[s.pid,s.kind,s.admission]),unadmittedWardenRootsV1(rows as any,subs,[],[],REPO_LIGHT_WARDEN_DOORS_V1).map(s=>s.pid));
}
