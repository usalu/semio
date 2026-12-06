import cp from "node:child_process";
const orig=cp.spawnSync;let n=0,ms=0;
(cp as any).spawnSync=(...a:any[])=>{const t=performance.now();try{return (orig as any)(...a);}finally{n++;ms+=performance.now()-t;}};
(globalThis as any).__spawns=()=>({n,ms});
