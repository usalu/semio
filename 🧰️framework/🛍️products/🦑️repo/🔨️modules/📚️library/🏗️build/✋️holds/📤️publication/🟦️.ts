import{readFileSync}from"node:fs";
import{join,resolve}from"node:path";
import{machinePathV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import reinstall from"../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json"with{type:"json"};
import{BUILD_HOLDS_PROTOCOL_V1 as H,buildHoldFileOfV1,buildHoldMachineOfV1,type BuildHoldFileV1,type BuildHoldMachineV1}from"../🟦️.ts";
import schema from"./🧬️schema/🔣️.json"with{type:"json"};

const names=schema.definitions.Policy.const.names as readonly("native"|"self-reinstall")[],texts=schema.definitions.Texts.const;
/** 📮️ Why one hold stops or frees a publication. @see ./🧬️schema/🔣️.json `Code` */
export type PublicationHoldCodeV1="released"|"held"|"not-declared"|"no-machine"|"origin-unknown"|"file-missing"|"file-invalid"|"no-store";
/** 🚧️ Whether a publication is held, hold by hold. */
export type PublicationHoldV1=Readonly<{held:boolean;rows:readonly Readonly<{name:"native"|"self-reinstall";code:PublicationHoldCodeV1}>[]}>;

/** ⚖️ The verdict of a publication: free only where a release of both holds names this machine, or where there is neither a machine record nor a fleet store and so nothing to publish into. No command of a person and no environment variable opens it.
 * @see ./🧪️vectors.json the shared vectors, ./🐍️.py the oracle */
export function publicationHoldV1(input:Readonly<{machine:BuildHoldMachineV1;store:boolean;file:BuildHoldFileV1}>):PublicationHoldV1{
 const{machine,store,file}=input,code=(name:"native"|"self-reinstall"):PublicationHoldCodeV1=>{
  if(machine.kind==="absent"&&!store)return"no-store";
  if(file.kind!=="ok")return file.kind==="missing"?"file-missing":"file-invalid";
  const hold=file.holds[name];
  if(hold===undefined)return"not-declared";
  if(machine.kind!=="origin")return machine.kind==="absent"?"no-machine":"origin-unknown";
  return hold.released.includes(machine.origin)?"released":"held";
 };
 const rows=names.map(name=>({name,code:code(name)}));
 return{held:rows.some(row=>row.code!=="released"&&row.code!=="no-store"),rows};
}

const read=(path:string):string|undefined=>{try{return readFileSync(path,"utf8");}catch(error){return(error as NodeJS.ErrnoException).code==="ENOENT"?undefined:"\u0000";}};

/** 📖️ {@link publicationHoldV1} of the checkout at `root` as it is on disk now; `store` says whether a fleet store is configured. The machine record of the checkout itself counts before a moved machine state, so moving that state frees nothing. */
export function publicationHoldForRootV1(root:string,store:boolean):PublicationHoldV1{
 let moved:string|undefined;
 const own=read(join(root,...H.machineFile));
 if(own===undefined)try{moved=read(machinePathV1(root,...H.machineFile));}catch{moved="\u0000";}
 return publicationHoldV1({machine:buildHoldMachineOfV1(own??moved),store,file:buildHoldFileOfV1(read(join(root,H.file)))});
}

/** 🗣️ One line of a publication hold text, in the language of the environment, in both when none is set. */
export function publicationHoldTextV1(key:keyof typeof texts.en,values:Readonly<Record<string,string>>,environment:Readonly<Record<string,string|undefined>>):string{
 const asked=environment.SEMIO_LANGUAGE;
 return(asked==="en"||asked==="de"?[asked]:["en","de"]as const).map(language=>texts[language as"en"|"de"][key].replace(/\{(\w+)\}/gu,(_,name:string)=>values[name]??"?")).join(" / ");
}

const refused=(key:"publication"|"install",root:string,store:boolean,say:(line:string)=>void,environment:Readonly<Record<string,string|undefined>>):boolean=>{
 const verdict=publicationHoldForRootV1(root,store);
 if(!verdict.held)return false;
 say(publicationHoldTextV1(key,{holds:verdict.rows.filter(row=>row.code!=="released").map(row=>`${row.name} (${row.code})`).join(", "),file:resolve(root,H.file)},environment));
 return true;
};

/** 🛑️ Reads the holds now and says why a publication is refused; `true` means write nothing. */
export const publicationRefusedV1=(root:string,store:boolean,say:(line:string)=>void,environment:Readonly<Record<string,string|undefined>>):boolean=>refused("publication",root,store,say,environment);

/** 🚫️ Whether an automatic install (source `heal`: the background self-reinstall and the heal run) is refused before it builds, because what it builds may not be published. A person's install runs and publishes nothing.
 * @see ../../⌨️command/🛂️admission/🧬️schema/🔁️reinstall.json */
export const automaticInstallRefusedV1=(root:string,store:boolean,say:(line:string)=>void,environment:Readonly<Record<string,string|undefined>>):boolean=>environment[reinstall.installSource]===reinstall.installSourceHeal&&refused("install",root,store,say,environment);

/** 🙋️ The word with which a person installs the native `repo` by hand in spite of a hold; only ever an argument, never an environment variable, so nothing a person starts can hand it on. */
export const INSTALL_BY_HAND_WORD_V1=schema.definitions.Policy.const.byHand.word;
/** 🚪️ Whether an install of the native `repo` is refused, asked before the build whose result it would install. A machine without a hold passes. On a held one everything that runs by itself is refused, and whoever cannot show that a person started it counts as running by itself (a readiness file of any age): the mark `heal` ends quietly with `true`, any other caller gets an error that names the hold file and the word. With the word a person passes; the publication stays refused by {@link publicationRefusedV1}.
 * @see ./⌨️command/🟦️.ts the same question for the bootstrap scripts */
export function installRefusedV1(root:string,store:boolean,arguments_:readonly string[],say:(line:string)=>void,environment:Readonly<Record<string,string|undefined>>):boolean{
 const verdict=publicationHoldForRootV1(root,store);
 if(!verdict.held)return false;
 if(automaticInstallRefusedV1(root,store,say,environment))return true;
 const line=(key:"byHand"|"unattended")=>publicationHoldTextV1(key,{holds:verdict.rows.filter(row=>row.code!=="released").map(row=>`${row.name} (${row.code})`).join(", "),file:resolve(root,H.file),word:INSTALL_BY_HAND_WORD_V1,command:schema.definitions.Policy.const.byHand[process.platform==="win32"?"windows":"unix"]},environment);
 if(!arguments_.includes(INSTALL_BY_HAND_WORD_V1))throw Error(line("unattended"));
 say(line("byHand"));
 return false;
}
