import {withCurrentBunWorkspaceOwnershipV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🟦️bun/🟦️.ts";
const root="/Users/ueli/Documents/semio";const t0=performance.now();let last=0,n=0,kinds:Record<string,number>={};
const c=new AbortController();
await withCurrentBunWorkspaceOwnershipV1(root,{kind:"all"},{signal:c.signal,advance:async(p:any)=>{n=p.completedOperations;if(n===1)console.log(JSON.stringify(p));const now=performance.now();if(now-last>5000){last=now;console.log(((now-t0)/1000).toFixed(1)+"s",JSON.stringify(p).slice(0,300));}}},async(custody:any)=>{console.log("done",((performance.now()-t0)/1000).toFixed(1)+"s","ops",n,"scopes",custody.scopes.length);});
