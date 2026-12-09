import{readFileSync}from"node:fs";import{brotliDecompressSync}from"node:zlib";import{join}from"node:path";
const directory="/Users/ueli/Documents/semio/.cache/f/closure-graph",head=JSON.parse(readFileSync(join(directory,"head.json"),"utf8")),read=name=>JSON.parse(brotliDecompressSync(readFileSync(join(directory,"c",name+".json.br"))).toString("utf8"));
const sizes={};let n=0;const witnessFields={};let shown=0;
for(const digest of head.chunks)if(digest!==null)for(const[key,name,kind,rowDigest,edges,extra]of read(digest).records){n++;
 sizes.keys=(sizes.keys??0)+key.length;sizes.names=(sizes.names??0)+name.length;sizes.edges=(sizes.edges??0)+edges.reduce((s,e)=>s+e.length,0);
 for(const[k,v]of Object.entries(extra??{}))sizes["extra."+k]=(sizes["extra."+k]??0)+JSON.stringify(v).length;
 const w=extra?.witness;if(w)for(const[k,v]of Object.entries(w))witnessFields[k]=(witnessFields[k]??0)+JSON.stringify(v).length;
 if(shown++<1)console.log(JSON.stringify({key,name,kind,extraKeys:Object.keys(extra??{}),witnessKeys:Object.keys(w??{}),base:w?.base}).slice(0,300));
}
console.log(n,JSON.stringify(sizes),JSON.stringify(witnessFields));
const pool=read(head.pool);console.log("pool bases",pool.bases.length,JSON.stringify(pool.bases.map(b=>Object.fromEntries(Object.entries(b).map(([k,v])=>[k,Array.isArray(v)?v.length:v])))).slice(0,400));
