import {call} from "./mesh-call.mjs";
const [peer,...dirs]=process.argv.slice(2);
const a=await call(peer,"listing",{dirs},120);
console.log(JSON.stringify(a.answer?.result??a,null,0).replace(/\],\[/g,"],\n["));
