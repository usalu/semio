const B=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/";
console.error("start");const {readBuildOwnerRegistryV1}=await import(B+"🚪️admission/🟦️.ts");
const inf=await import(B+"📥️inference/🟨️.mjs");
const root=process.cwd(),registry=readBuildOwnerRegistryV1(JSON.parse(inf.readBuildOwnerRegistrySourceV1(root)));
const [name,...targets]=process.argv.slice(2);
const owner=registry.owners.find((o:any)=>o.name===name)!;
const {createSourceOwnerResolverV1}=await import(B+"🚪️admission/🟦️.ts");
const sourceOwner=createSourceOwnerResolverV1(registry);
console.error("discovering");const facts=await inf.discoverBuildOwnerAdmissionFactsV1(owner,targets,registry,{workspaceRoot:root},[]);
const by:Record<string,string[]>={};
for(const f of facts.files){const o=sourceOwner(f)??"(none)";(by[o]??=[]).push(f);}
console.log(JSON.stringify({owner:name,targets,files:facts.files.length,dependencies:facts.dependencies.length,owners:Object.keys(by).length,top:Object.entries(by).sort((a,b)=>b[1].length-a[1].length).slice(0,25).map(([o,f])=>[o,f.length,f[0]])},null,1));
