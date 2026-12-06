import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {createRequire} from "node:module";
import {parseArgs} from "node:util";

const [build,dependencies]=process.argv.slice(2);
const require=createRequire(join(dependencies,"manifest.cjs"));
const Ajv=require("ajv");
const ajv=new Ajv({strict:true});
const load=async path=>JSON.parse(await readFile(join(build,path),"utf8"));
const owner="🕸️graph/🕰️generations/📖️documents";
const worker=await load(owner+"/📡️worker/🔣️.json");
const corpus=await load(owner+"/🧪️tests/pinned-catalogue.json");
const report=await load("📊️reporting/🧬️schema/🔣️.json");
const legal=ajv.compile(report);
const file=worker.definitions.Ingress.const.reportOption.slice(2);
const rules=worker.definitions.PinnedCatalogue.const,names=rules.reportSubjects;
const admission=(await load("🧬️schema/🚪️admission.json")).$defs.execOwnerSelection.const;
const name=value=>value.length>0&&value.length<=admission.maximumSelectorCharacters
 && ![...rules.projectAliasPrefixes,...admission.rosterPrefixes].some(prefix=>value.startsWith(prefix))
 && !admission.rosterMetacharacters.some(part=>value.includes(part));
let checked=0;
for(const row of corpus.cases.filter(row=>row.argv.some(word=>word===("--"+file)||word.startsWith("--"+file+"=")))){
 let expected=null;
 try{
  const {tokens,positionals,values}=parseArgs({args:row.argv,allowPositionals:true,tokens:true,options:{
   tool:{type:"string"},lang:{type:"string"},[file]:{type:"string"},json:{type:"boolean"},"graph-policy":{type:"string"},
  }});
  const [operation,subject,project]=positionals;
  const selection=operation==="graph"&&positionals.length===1?[operation]:
   operation==="show"&&positionals.length===2?[subject]:
   operation==="show"&&positionals.length===3&&subject==="project"&&name(project)?[subject,project]:null;
  if(selection&&names.includes(selection[0])&&values.tool==="semio"&&(!values["graph-policy"]||values["graph-policy"]==="current")&&
     tokens.filter(token=>token.kind==="option"&&token.name===file).length===1&&legal(values[file]))
    expected=[...selection,values[file]];
 }catch(error){if(!String(error.code).startsWith("ERR_PARSE_ARGS"))throw error;}
 assert.deepEqual(expected,row.result,row.argv.join(" "));
 ++checked;
}
console.log(JSON.stringify({pinnedReportCases:checked,reportSubjects:names}));
