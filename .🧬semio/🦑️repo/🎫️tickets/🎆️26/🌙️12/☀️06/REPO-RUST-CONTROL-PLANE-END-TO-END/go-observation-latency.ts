import {join} from "node:path";
import {pathToFileURL} from "node:url";
import {deepStrictEqual} from "node:assert";
const base = "🧰️framework/🛍️products/🦑️repo/🔨️modules";
const planner = join(base,"📚️library/🧪️testing/🐹️go-plan/🟦️.ts");
const module = join(process.cwd(),base,"🚀️launcher/📦️packages/🐹️go");
const [held, live] = await Promise.all([process.argv[2]!,process.cwd()].map(root=>import(pathToFileURL(join(root,planner)).href)));
const plans = [()=>held.canonicalGoPlan(module),()=>live.observeCanonicalGoPlanV1(module,new AbortController().signal)];
const samples:number[][] = [[],[]];
const baseline = await plans[0]!();
for(let pair=-3;pair<25;pair++){
 for(const trial of (pair%2===0?[0,1]:[1,0])){
  const start=performance.now(),plan=await plans[trial]!(),elapsed=performance.now()-start;
  deepStrictEqual(plan,baseline);
  if(pair>=0)samples[trial]!.push(elapsed);
 }
}
const quantile=(values:number[],fraction:number)=>[...values].sort((a,b)=>a-b)[Math.ceil(values.length*fraction)-1];
console.log(JSON.stringify({pairs:25,packages:baseline.packages.length,overlayEntries:Object.keys(baseline.replacements).length,medianMs:samples.map(a=>quantile(a,.5)),p95Ms:samples.map(a=>quantile(a,.95))}));
