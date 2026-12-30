export {};
const [mode,root,module]=process.argv.slice(2) as ["sync"|"yielding",string,string];
const rust=await import(module+"/🦀️rust-change/🟦️.ts"),ownership=await import(module+"/🦀️rust-change/🧭️ownership/🟦️.ts");
const controller=new AbortController(),slow=()=>{Atomics.wait(new Int32Array(new SharedArrayBuffer(4)),0,0,20);};
process.on("SIGINT",()=>{console.log("cancelling");controller.abort();if(mode==="sync")process.exit(130);});
const manifests=ownership.rustFindManifestsV1(root);
console.log("ready");
try{
 if(mode==="sync")ownership.rustReadCratesV1(root,undefined,manifests,slow);
 else await rust.rustGraphYieldingV1(root,{manifests,tick:slow,signal:controller.signal});
 console.log("finished");
}catch{process.exit(130);}
