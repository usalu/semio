import {mkdtempSync,mkdirSync,writeFileSync,readFileSync,readdirSync,statSync,rmSync,existsSync,symlinkSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,dirname,resolve} from "node:path";
const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land";
const {landCheckoutV1,landDeleteV1}=await import(L+"/🟦️.ts") as any;
const {landTextV1}=await import(L+"/📖️texts/🟦️.ts") as any;
const {isRepoErrorV1}=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts") as any;
const scenarios=[
 {name:"checkout stages existing and new files with base hashes",files:{"a/x.ts":"alpha\n","b.txt":"beta","dir/inner.txt":"i"},steps:[
  {op:"checkout",paths:["a/x.ts","new.ts"],lane:"agent",title:"First"},
  {op:"checkout",paths:["b.txt"],lane:"",title:""},
  {op:"checkout",paths:["a/x.ts"],lane:"other",title:""}]},
 {name:"delete stages the base and drops the staged copy, checkout takes it back",files:{"a/x.ts":"alpha\n","c.ts":"gamma"},steps:[
  {op:"checkout",paths:["c.ts"],lane:"agent",title:"T"},
  {op:"delete",paths:["a/x.ts","c.ts"]},
  {op:"checkout",paths:["c.ts"],lane:"agent",title:""}]},
 {name:"delete without a stage starts one and refuses a missing file",files:{"z.ts":"zed"},steps:[
  {op:"delete",paths:["z.ts"]},
  {op:"delete",paths:["gone.ts"]}]},
 {name:"refusals name the offending path",files:{"d/e.txt":"e"},steps:[
  {op:"checkout",paths:["../outside.txt"],lane:"agent",title:""},
  {op:"checkout",paths:["node_modules/x.js"],lane:"agent",title:""},
  {op:"checkout",paths:["d"],lane:"agent",title:""},
  {op:"checkout",paths:["x".repeat(300)],lane:"agent",title:""}]},
];
const walk=(base:string,prefix=""):Record<string,string>=>{
 const found:Record<string,string>={};
 if(!existsSync(base))return found;
 for(const entry of readdirSync(base,{withFileTypes:true})){
  const path=prefix===""?entry.name:prefix+"/"+entry.name;
  if(entry.isDirectory())Object.assign(found,walk(join(base,entry.name),path));else found[path]=readFileSync(join(base,entry.name),"utf8");
 }
 return found;
};
const output:any[]=[];
for(const scenario of scenarios){
 const root=mkdtempSync(join(tmpdir(),"land-oracle-"));
 for(const [path,text] of Object.entries(scenario.files)){mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);}
 const stage=join(root,"stage-dir"),steps:any[]=[];
 for(const step of scenario.steps as any[]){
  const row:any={...step};
  try{
   const lines:Record<string,string[]>={en:[],de:[]};
   for(const language of ["en","de"] as const){
    if(step.op==="checkout"){
     if(language==="en"){
      const {rows}=landCheckoutV1(root,stage,step.paths,{lane:step.lane,title:step.title},root);
      row.rows=rows;
     }
     for(const entry of row.rows)lines[language].push(landTextV1(language,entry.state==="new"?"checkout.new":"checkout.existing",{path:entry.path}));
    }else{
     if(language==="en")landDeleteV1(root,stage,step.paths,root);
     for(const path of step.paths)lines[language].push(landTextV1(language,"checkout.deleted",{path}));
    }
   }
   row.result="ok";row.lines=lines;
  }catch(error){
   if(!isRepoErrorV1(error))throw error;
   row.result="refused";row.key=(error as any).key;row.values=(error as any).values;
   row.messages={en:landTextV1("en",(error as any).key.replace(/^land\./,""),(error as any).values),de:landTextV1("de",(error as any).key.replace(/^land\./,""),(error as any).values)};
  }
  row.stage=existsSync(join(stage,"stage.json"))?readFileSync(join(stage,"stage.json"),"utf8"):null;
  row.tree=walk(join(stage,"tree"));
  row.base=walk(join(stage,"base"));
  steps.push(row);
 }
 output.push({name:scenario.name,files:scenario.files,steps});
 rmSync(root,{recursive:true,force:true});
}
writeFileSync(process.argv[2]!,JSON.stringify(output,null,1)+"\n");
console.log("scenarios",output.length);
