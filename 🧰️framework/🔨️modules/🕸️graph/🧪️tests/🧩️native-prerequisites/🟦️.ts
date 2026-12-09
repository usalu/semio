import{defineTestAdapter,type AdapterContext}from"@semio-tech/framework/test/adapter";
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{pathToFileURL}from"node:url";

type Owner={packageRoot:string;target:string};
type Consumer={packageRoot:string;target:string;required:string[]};
type Corpus={owners:Owner[];consumers:Consumer[]};
type Selection={packageRoot:string;target:string;required:string[]};

const corpusOf=(ctx:AdapterContext):Corpus=>JSON.parse(new TextDecoder().decode(ctx.inputBytes("shared://🧩️native-prerequisites/🔣️.json")));

const ownerSelections=(corpus:Corpus):Selection[]=>corpus.owners.map(row=>({packageRoot:row.packageRoot,target:row.target.split(":")[0]+":build",required:[row.target]}));

async function scheduled(ctx:AdapterContext,selections:readonly Selection[]){
 const root=ctx.repoRoot,{cacheInternals}=await import(pathToFileURL(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/🟨️.mjs")).href);
 const contracts=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json"),"utf8")).generatorContracts;
 const manifests=new Map(),closures=new Map(),projection:Record<string,string[]>={};
 for(const row of selections){
  const name=row.target.split(":")[0]!,target=row.target.split(":")[1]!;
  const project:{name:string;root:string;targets:Record<string,{executor:string;options:{command:string};dependsOn?:string[]}>}={name,root:row.packageRoot,targets:{[target]:{executor:"nx:run-commands",options:{command:"repo ./📜️script.ts build"}}}};
  cacheInternals.withNativePreparation(project,root,contracts,manifests,new Map(),closures);
  const prerequisites=project.targets[target]!.dependsOn??[];
  projection[row.target]=row.required.filter(id=>prerequisites.includes(id)).sort();
 }
 return projection;
}

export default defineTestAdapter({implementation:"typescript",scenarios:{
 "component-with-a-transitive-graph-owner":{subject:async ctx=>({projection:await scheduled(ctx,corpusOf(ctx).consumers)})},
 "each-graph-owner-compiles-independently":{subject:async ctx=>({projection:await scheduled(ctx,ownerSelections(corpusOf(ctx)))})},
}});
