/** H220 proof: the staged cargo route against the LIVE fleet (workers that do not run the staged gate yet). The route runs here and only ships; if the fleet gives no verdict it returns the local row and nothing is compiled here.
 * usage (cwd = checkout): bun real-cargo.ts <mirror-dir> <crate> */
import {join,resolve} from "node:path";
const mirror=resolve(process.argv[2]!),crate=process.argv[3]!,root=process.cwd();
const {routeCargoV1}=await import(join(mirror,"fr","🦀️cargo","🟦️.ts"));
const began=Date.now();
const answer=await routeCargoV1(root,["--store=shared","--configuration=prototype","--","check","-p",crate,"--lib"],process.env,"en",{notice:(line:string)=>console.log("notice:",line),output:(text:string)=>console.log("output:",text.trimEnd())});
console.log(JSON.stringify({kind:answer.kind,ran:answer.ran,exitCode:answer.exitCode,args:answer.args,seconds:(Date.now()-began)/1000}));
process.exit(0);
