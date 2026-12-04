import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";

const checkout=process.cwd(),[repository,area,expected="native"]=process.argv.slice(2);
if(!repository||!area)throw Error("Expected a repository executable and an owned artifact directory");
const domain="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units";
const fixture=JSON.parse(readFileSync(join(domain,"⌨️command/🚏️plan/🧪️tests/🛠️cpp.json"),"utf8"));
const plan=JSON.parse(readFileSync(join(domain,"🛠️cpp/🏃️execution/🧪️tests/🔁️run.json"),"utf8"));
const root=join(area,"src"),store=join(area,expected,"receipts"),reports=join(area,expected,"reports");
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_REPO_PROFILE:"1",SEMIO_SOURCE_SNAPSHOT_MODE:"off",SEMIO_TOOL_REPO:repository};
const put=(path:string,text:string)=>{mkdirSync(dirname(path),{recursive:true});writeFileSync(path,text);};
for(const [name,text] of Object.entries(fixture.files))put(join(root,name),String(text));
put(join(root,"src/spare.cpp"),"int spare() { return 7; }\n");
put(join(root,"CMakeLists.txt"),fixture.files["CMakeLists.txt"]+"add_library(spare STATIC src/spare.cpp)\n");

let lastKeys:string[]=[];
for(const row of plan.cases){
 if(row.path)put(join(root,row.path),row.contents);
 const file=join(reports,row.name+".json"),start=performance.now();
 const subprocess=Bun.spawn([repository,"units","run","--for=cpp","--root",root,"--only",plan.only,"--concurrency=2","--receipts",store,"--file",file,"--json"],
  {cwd:checkout,env,stdout:"pipe",stderr:"pipe",timeout:240000});
 const [status,stdout,stderr]=await Promise.all([subprocess.exited,new Response(subprocess.stdout).text(),new Response(subprocess.stderr).text()]);
 const milliseconds=Math.round(performance.now()-start);
 put(join(reports,row.name+".log"),stderr);
 if(status!==0||(expected==="native")!==stderr.includes("units.native-cpp-run.served"))throw Error(stderr.slice(-7000));
 const actual=JSON.parse(stdout),onDisk=JSON.parse(readFileSync(file,"utf8"));
 if(JSON.stringify(actual)!==JSON.stringify(onDisk)||actual.ran!==row.ran||actual.hit!==row.hit||actual.cutoff!==row.cutoff||actual.failed||actual.blocked||actual.cancelled)throw Error(stdout);
 const units=actual.units as {id:string;key:string;status:string;milliseconds:number}[];
 if(JSON.stringify(units.map(unit=>unit.id))!==JSON.stringify(plan.selected))throw Error(stdout);
 const keys=units.map(unit=>unit.key);
 if(lastKeys.length&&keys.some((key,index)=>(key===lastKeys[index])!==(row.hit===2)))throw Error(stdout);
 lastKeys=keys;
 if(row.hit===2&&stderr.includes("units.native-cpp-exec.registered-tool"))throw Error("A settled cache hit reached the compiler");
 console.log(JSON.stringify({expected,case:row.name,milliseconds,ran:actual.ran,hit:actual.hit,cutoff:actual.cutoff,keys}));
}
