/** 🧭 Routes only the verified IFC release shell within its service-worker scope. */
export type OfflineAsset={readonly path:string;readonly version?:string;readonly sha256:string;readonly bytes:number};
export type ShellRequest={readonly method:string;readonly mode:string;readonly url:string};

/** 📍 Admits the entry navigation and exact static resource variants only. */
export function shellRoute(base:URL,request:ShellRequest,assets:ReadonlyMap<string,OfflineAsset>){
  if(request.method!=="GET")return undefined;
  const url=new URL(request.url);
  if(url.origin!==base.origin||!url.pathname.startsWith(base.pathname))return undefined;
  const path=url.pathname.slice(base.pathname.length);
  if(request.mode==="navigate"){
    return path===""||path==="index.html"?{kind:"index" as const,path:"index.html"}:undefined;
  }
  const asset=assets.get(path);
  if(!asset||path==="index.html")return undefined;
  const version=url.searchParams.get("v");
  const queries=[...url.searchParams.keys()];
  if(asset.version===undefined){
    if(queries.length)return undefined;
  }else if(version!==asset.version||queries.filter(key=>key==="v").length!==1
    ||queries.some(key=>key!=="v"&&(path!=="app.js"||key!=="retry"))
    ||url.searchParams.getAll("retry").length>1
    ||(url.searchParams.has("retry")&&!/^[1-9][0-9]{0,8}$/u.test(url.searchParams.get("retry")??"")))return undefined;
  return {kind:"asset" as const,path};
}
