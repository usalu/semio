import {withPagesTransaction} from "./pages-transaction.ts";
const [mode,site,candidate,point] = process.argv.slice(2);
await withPagesTransaction(site!,async tx=>{
 const recovered=tx.recover(mode==="recover-hold" ? phase=>{if(phase===point){console.log("CHECKPOINT "+phase);process.kill(process.pid,"SIGSTOP");}} : undefined);
 if(recovered) tx.finishCommitted();
 if(mode==="recover"||mode==="recover-hold")return;
 if(mode==="hold"){console.log("HELD");await new Promise(()=>{setInterval(()=>{},1000);});return;}
 await tx.install(candidate!,["tree-a","tree-b"],["storage-worker.js","release.json","404.html","index.html"],()=>{},async phase=>{if(phase===point){console.log("CHECKPOINT "+phase);await new Promise(()=>{setInterval(()=>{},1000);});}});
});
