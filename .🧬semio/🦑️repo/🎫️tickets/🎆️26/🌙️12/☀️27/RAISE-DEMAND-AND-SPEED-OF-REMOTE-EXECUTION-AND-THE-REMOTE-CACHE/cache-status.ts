/** 🗄️ What the hub's cache server says about itself: how much it holds, its limits, evictions and refusals. Read only, one signed request. Usage, from the checkout root on the hub: bun cache-status.ts */
const base="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts";
const {remoteCacheFetchV1,resolveRemoteCacheV1}=await import(base),root=process.cwd(),environment={...process.env,SEMIO_WORKSPACE_ROOT:root},resolution=resolveRemoteCacheV1(environment,{root}),call=remoteCacheFetchV1(environment,{root});
const answer=await (await call(resolution.contract.endpoint.replace(/\/+$/u,"")+"/status",{signal:AbortSignal.timeout(40000)})).json() as any;
const show=(value:any,path=""):void=>{if(value!==null&&typeof value==="object"&&!Array.isArray(value)){for(const [key,inner] of Object.entries(value))if(path.split("/").length<6)show(inner,path+"/"+key);}else if(/byte|limit|maximum|evict|free|reserve|entries|blobs|quota|full|age|retention|floor|refus|cas|pin/iu.test(path))console.log(path,JSON.stringify(value)?.slice(0,120));};
show(answer);
