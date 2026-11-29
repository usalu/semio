import{test,expect}from"bun:test";
import{readFileSync}from"node:fs";
import{join,resolve}from"node:path";
const ROOT="/Users/ueli/Documents/semio",P=ROOT+"/🧰️framework/🔨️modules/🏃️process",L=ROOT+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const{discoverProcessTestFilesV1,expandProcessTestSuiteV1,processTestCoverageV1,readProcessTestTableV1,aggregatedProcessTestFilesV1}=await import(P+"/🧪️testing/🗂️suites/🟦️.ts");
const{processPlatformCausesOfSuiteV1,processPlatformFindingsV1,processPlatformVerdictV1,readProcessPlatformPolicyV1}=await import(P+"/🧪️testing/🗂️suites/🖥️platforms/🟦️.ts");
const here=import.meta.dir,hosts=["darwin","linux","win32"],roots={process:P,caching:L+"/⚡️caching",build:L+"/🏗️build"}as const;
const doc=(name:string)=>JSON.parse(readFileSync(join(here,name),"utf8"));
const tables=()=>Object.fromEntries(Object.keys(roots).map(k=>[k,readProcessTestTableV1(doc(k+".json"))]))as Record<keyof typeof roots,ReturnType<typeof readProcessTestTableV1>>;
const skip=new Set(["build/build-command-line"]);
test("every test file of the three roots is routed by exactly one suite, with the proof tables",()=>{
 const t=tables(),rows:Record<string,unknown>={};
 for(const k of Object.keys(roots)as(keyof typeof roots)[]){const c=processTestCoverageV1(roots[k],t[k],discoverProcessTestFilesV1(roots[k]));rows[k]={unrouted:c.unrouted.length,duplicated:c.duplicated.length,filtered:c.filtered.length,missing:c.missing.length,staleHelpers:c.staleHelpers.length};console.log("COVERAGE",k,JSON.stringify(rows[k]),JSON.stringify(c.unrouted));}
 expect(JSON.stringify(rows)).toBe(JSON.stringify(Object.fromEntries(Object.keys(roots).map(k=>[k,{unrouted:0,duplicated:0,filtered:0,missing:0,staleHelpers:0}]))));
});
test("the platform verdicts follow the evidence and no suite leaves a host out while cacheable, with the proof tables",()=>{
 const t=tables(),ci=JSON.parse(readFileSync(L+"/🏗️build/🧾️ci-report/🗂️suites/🔣️.json","utf8"))as{mustRun:Record<string,{table:string;suite:string}[]>},need=new Set([...ci.mustRun.all,...ci.mustRun.win32!].map(r=>r.table+"/"+r.suite)),rules=readProcessPlatformPolicyV1();
 const wrong:string[]=[],open:string[]=[],findings:Record<string,unknown>={};let suites=0;
 const projects={process:doc("process-project.json"),caching:doc("caching-project.json"),build:doc("caching-project.json")};
 for(const k of Object.keys(roots)as(keyof typeof roots)[]){
  findings[k]=processPlatformFindingsV1(t[k]);
  const found=discoverProcessTestFilesV1(roots[k]),targets=projects[k].targets as Record<string,{cache?:boolean;options?:{command?:string};metadata?:{semio?:{cache?:{class?:string}}}}>,byId=new Map<string,string>();
  for(const[tn,row]of Object.entries(targets)){const m=/ test (\S+)$/u.exec(row.options?.command??"");if(m)byId.set(m[1]!,tn);}
  for(const suite of t[k].suites){
   suites++;const key=k+"/"+suite.id;
   if(skip.has(key))continue;
   const v=processPlatformVerdictV1(processPlatformCausesOfSuiteV1(suite,roots[k],expandProcessTestSuiteV1(suite,found,t[k]),rules),need.has(key));
   if(JSON.stringify(suite.platforms)!==JSON.stringify(v.platforms)||JSON.stringify(suite.platformCauses??[])!==JSON.stringify(v.platformCauses))wrong.push(key);
   if(suite.platforms&&!hosts.every(h=>(suite.platforms as readonly string[]).includes(h))){const target=targets[byId.get(suite.id)??""];if(!target||target.cache!==false||target.metadata?.semio?.cache?.class!=="live")open.push(key);}
  }
 }
 console.log("PLATFORM suites",suites,"outOfStep",wrong.length,JSON.stringify(wrong),"cacheableLeavingAHost",open.length,JSON.stringify(open),"findings",JSON.stringify(findings));
 expect({wrong,open,findings:Object.values(findings).flatMap(f=>Object.values(f as object).flat())}).toEqual({wrong:[],open:[],findings:[]});
});
test("no test file of the termination tree imports another, with the staged termination test",()=>{
 const root=join(here,"termination-root"),found=discoverProcessTestFilesV1(root),rows=aggregatedProcessTestFilesV1(root,found);
 console.log("AGGREGATED",found.length,JSON.stringify(rows));
 expect(found.length).toBe(6);expect(rows).toEqual([]);
});
