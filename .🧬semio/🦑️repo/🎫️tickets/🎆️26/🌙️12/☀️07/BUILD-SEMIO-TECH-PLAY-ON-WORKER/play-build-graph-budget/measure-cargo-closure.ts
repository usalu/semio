await import(process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs");await new Promise(r=>setTimeout(r,3000));
const L=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🦀️native-manifests/🟨️.mjs";
const {nativeDependencyRoots}=await import(L);
const root=process.cwd();
const t=JSON.parse(await Bun.file(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json").text());
const rows:any[]=[];
for(const [id,c] of Object.entries<any>(t.generatorContracts)){
 if(!String(c.target??"").endsWith(":graph-generate"))continue;
 const started=performance.now(),roots=nativeDependencyRoots(c.ownerPath,root,true,new Map(),new Map());
 rows.push({id,target:c.target,cargoClosureRoots:roots.length,ms:Math.round(performance.now()-started)});
}
console.log(JSON.stringify(rows,null,1));
