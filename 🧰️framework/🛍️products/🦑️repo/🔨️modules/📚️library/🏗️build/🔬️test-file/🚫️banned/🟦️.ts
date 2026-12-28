import {join} from "node:path";
import carried from "./📌️built-in/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {validateJsonSchemaSubset} from "../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {landLiveTextV1} from "../../🚉️land/📖️live-read/🟦️.ts";

export type TestFilePlaceV1="testFile"|"stageRun"|"worker";
export type TestFileBanRowV1=Readonly<{path:string;reason:Readonly<{en:string;de:string}>;allowed:string|Readonly<{places:readonly string[];withEnvironment?:Readonly<Record<string,string>>}>;requiresText?:string}>;
export type TestFileBanProblemV1=Readonly<{which:"live"|"built-in";path:string;problem:string}>;
export type TestFileBansV1=Readonly<{rows:readonly TestFileBanRowV1[];problems?:readonly TestFileBanProblemV1[];unusable?:boolean}>;
export type TestFileBanRequestV1=Readonly<{root:string;liveRoot:string;files:readonly string[];place:TestFilePlaceV1;environment:Readonly<Record<string,string|undefined>>;language:"en"|"de";selection?:string}>;
export type TestFileBanVerdictV1=Readonly<{refused:ReadonlyMap<string,string>;notices:readonly string[]}>;

export const TEST_FILE_PLACE_VARIABLE_V1="SEMIO_TEST_PLACE";
/** 🧑‍🔬️ The variable that lets exactly one named file of the list through, with its reason: `<file>: <why>`. */
export const TEST_FILE_SUPERVISED_VARIABLE_V1="SEMIO_TEST_FILE_SUPERVISED";
/** 🔢️ The exit code of a call in which nothing failed and at least one file was not run because a ban list names it: neither passed nor failed.
 * Two limits, both outside this module: a task runner (`repo run`, `repo test` through Nx or Bazel) knows only passed and failed, so it shows such a task as failed (never cached, never passed); a generic `repo fleet run` command maps every non-zero exit to "failed" too (a `test-file` there is judged by its receipt, which never calls it passed). */
export const TEST_FILE_BANNED_EXIT_V1=5;
const POLICY=["🧰️framework","🛍️products","🦑️repo","🔨️modules","📚️library","🏗️build","🔬️test-file","🚫️banned","🔣️.json"] as const;

const TEXTS={
 en:{contained:"{selection} contains {file}, which nobody starts this way: {reason}. Allowed: {allowed}. For one supervised run name the file itself and set {variable}=\"{file}: <why>\".",refused:"Refused, nobody starts {file} this way: {reason}. Allowed: {allowed}. For one supervised run set {variable}=\"{file}: <why>\".",never:"never",places:"as {places}",environment:"with {names}",unprotected:"Refused, {file} is an old text without its protection (it does not contain `{need}`): {reason}. Run the version that has it.",supervised:"Supervised run of {file}, allowed by {variable}: {why}",problem:"The {which} ban list {path} cannot be used ({problem}); the other one holds alone.",unusable:"No ban list can be used ({problems}): no test file starts.",testFile:"plain repo test-file",stageRun:"repo stage test or the landing",worker:"a run on a fleet worker"},
 de:{contained:"{selection} enthält {file}, das so niemand startet: {reason}. Erlaubt: {allowed}. Für einen beaufsichtigten Lauf die Datei selbst nennen und {variable}=\"{file}: <warum>\" setzen.",refused:"Abgelehnt, {file} startet so niemand: {reason}. Erlaubt: {allowed}. Für einen beaufsichtigten Lauf {variable}=\"{file}: <warum>\" setzen.",never:"nie",places:"als {places}",environment:"mit {names}",unprotected:"Abgelehnt, {file} ist eine alte Fassung ohne ihren Schutz (sie enthält `{need}` nicht): {reason}. Die Fassung ausführen, die ihn hat.",supervised:"Beaufsichtigter Lauf von {file}, erlaubt durch {variable}: {why}",problem:"Die Verbotsliste ({which}) {path} ist nicht verwendbar ({problem}); die andere gilt allein.",unusable:"Keine Verbotsliste ist verwendbar ({problems}): keine Testdatei startet.",testFile:"bloßes repo test-file",stageRun:"repo stage test oder die Landung",worker:"ein Lauf auf einem Flotten-Worker"}
} as const;
const say=(language:"en"|"de",key:keyof typeof TEXTS["en"],values:Readonly<Record<string,string>>={}):string=>Object.entries(values).reduce<string>((text,[name,value])=>text.split("{"+name+"}").join(value),TEXTS[language][key]);

/** 🏠️ Where a run happens: on a fleet worker, in an overlay, or as a plain call. */
export const testFilePlaceV1=(environment:Readonly<Record<string,string|undefined>>,overlay:boolean):TestFilePlaceV1=>environment[TEST_FILE_PLACE_VARIABLE_V1]==="worker"?"worker":overlay?"stageRun":"testFile";

const rowsOf=(list:unknown):readonly TestFileBanRowV1[]=>{
 const problems=validateJsonSchemaSubset(schema as never,list,schema as never);
 if(problems.length)throw Error(JSON.stringify(problems[0]));
 return (list as {rows:readonly TestFileBanRowV1[]}).rows;
};

/** 📖️ The two ban lists together: the one of the live checkout, read now, and the one the tools were built with (`📌️built-in`). Every row of either holds, so a new ban holds at once and without a promotion, and a ban lifted in the live list holds until the built-in one is updated by a landing that changes the tools anyway; the live list is never a file of the tools. One list that is missing, unreadable or outside its schema is named and the other holds alone; with neither, nothing starts.
 * @see ./🧬️schema/🔣️.json */
export function readTestFileBansV1(liveRoot:string,builtIn:unknown=carried):TestFileBansV1{
 const rows:TestFileBanRowV1[]=[],problems:TestFileBanProblemV1[]=[];
 for(const [which,path,read] of [["live",join(liveRoot,...POLICY),(path:string)=>JSON.parse(landLiveTextV1(path))],["built-in",join(...POLICY.slice(0,-1),"📌️built-in","🔣️.json"),()=>builtIn]] as const){
  try{rows.push(...rowsOf(read(path)));}catch(error){problems.push({which,path,problem:String((error as Error).message??error).slice(0,200)});}
 }
 return {rows,problems,unusable:problems.length===2};
}

const fits=(row:TestFileBanRowV1,request:TestFileBanRequestV1):boolean=>typeof row.allowed!=="string"&&row.allowed.places.includes(request.place)&&Object.entries(row.allowed.withEnvironment??{}).every(([name,value])=>request.environment[name]===value);

/** 🦺️ Whether the version that would run, the one of the tree `root`, holds the text its row requires. */
const protectedText=(row:TestFileBanRowV1,root:string,file:string):boolean=>{
 if(row.requiresText===undefined)return true;
 try{return landLiveTextV1(join(root,file)).includes(row.requiresText);}catch{return false;}
};

const allowedText=(row:TestFileBanRowV1,language:"en"|"de"):string=>{
 if(typeof row.allowed==="string")return say(language,"never");
 const places=say(language,"places",{places:row.allowed.places.map(place=>say(language,place as TestFilePlaceV1)).join(", ")}),names=Object.entries(row.allowed.withEnvironment??{}).map(([name,value])=>name+"="+value);
 return [places,...names.length?[say(language,"environment",{names:names.join(", ")})]:[]].join(", ");
};

/** 🗂️ The entries of the list a folder selection contains: the files and folders it names below `folder`, and the banned folder `folder` itself lies in. A folder whose name only begins the same contains nothing of it. */
export const testFileFolderBannedV1=(folder:string,rows:readonly TestFileBanRowV1[]):readonly string[]=>[...new Set(rows.map(row=>row.path).filter(path=>(path+"/").startsWith(folder+"/")||(folder+"/").startsWith(path+"/")))];

/** 🚫️ Which of the files of one call may not start, each with its reason and the allowed way; `root` is the tree that would run, `liveRoot` the checkout whose list holds. The supervised variable lets exactly the file it names through, with its reason shown, and never an old text without its protection. */
export function testFileBannedV1(request:TestFileBanRequestV1,bans:TestFileBansV1=readTestFileBansV1(request.liveRoot)):TestFileBanVerdictV1{
 const said=(bans.problems??[]).map(row=>say(request.language,"problem",row));
 if(bans.unusable){
  const message=say(request.language,"unusable",{problems:(bans.problems??[]).map(row=>row.path+": "+row.problem).join("; ")});
  return {refused:new Map(request.files.map(file=>[file,message])),notices:[...said,message]};
 }
 const refused=new Map<string,string>(),notices:string[]=[...said];
 const named=request.environment[TEST_FILE_SUPERVISED_VARIABLE_V1]??"",cut=named.indexOf(": "),supervised=cut<0?"":named.slice(0,cut),why=cut<0?"":named.slice(cut+2).trim();
 for(const file of request.files){
  const rows=bans.rows.filter(row=>file===row.path||file.startsWith(row.path+"/"));
  if(!rows.length)continue;
  const watched=file===supervised&&why!=="",forbidding=rows.find(row=>!watched&&!fits(row,request)),unprotected=forbidding===undefined?rows.find(row=>!protectedText(row,request.root,file)):undefined;
  if(forbidding===undefined&&unprotected===undefined){
   if(rows.some(row=>!fits(row,request)))notices.push(say(request.language,"supervised",{file,variable:TEST_FILE_SUPERVISED_VARIABLE_V1,why}));
   continue;
  }
  const row=(forbidding??unprotected)!,reason=row.reason[request.language];
  const text=forbidding===undefined?say(request.language,"unprotected",{file,need:row.requiresText!,reason}):say(request.language,request.selection===undefined?"refused":"contained",{selection:request.selection??"",file,reason,allowed:allowedText(row,request.language),variable:TEST_FILE_SUPERVISED_VARIABLE_V1});
  refused.set(file,text);notices.push(text);
 }
 return {refused,notices};
}
