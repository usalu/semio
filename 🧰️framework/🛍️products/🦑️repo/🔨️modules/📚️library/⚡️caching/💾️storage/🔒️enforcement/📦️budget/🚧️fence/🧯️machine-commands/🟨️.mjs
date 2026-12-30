import {createRequire} from "node:module";
import {tmpdir} from "node:os";
import {delimiter,isAbsolute,join,resolve,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};

/** 🪤️ Required, not imported: an early import of these modules would keep a later wrapper of a test out of its named imports. */
const require=createRequire(import.meta.url),{spawnSync}=require("node:child_process"),{existsSync,realpathSync}=require("node:fs");
const DEVICE=/^(?:\/dev\/)?r?(disk\d+)(?:s\d+)*$/u,IMAGE=new RegExp("\\.(?:"+policy.images.join("|")+")$","iu"),started=tmpdir();
const patterns=(policy.programs.powershell.patterns??[]).map(pattern=>new RegExp(pattern,"iu"));
const physical=path=>{for(let head=path,tail=[];;){try{return join(realpathSync.native(head),...tail);}catch{}const at=head.lastIndexOf(sep);if(at<=0)return path;tail.unshift(head.slice(at+1));head=head.slice(0,at);}};

/** 🏷️ The name of a program without its folder, the Windows suffix and its letter case. */
const nameOf=program=>{const name=program.split(/[\\/]/u).at(-1).toLowerCase().replace(/\.(?:exe|cmd|bat)$/u,"");return policy.aliases[name]??name;};

/** 🔤️ The words and operators of a shell text: quotes and comments removed, redirections and their targets left out, the texts of command substitutions and of here-documents beside the word or the command they belong to. */
function shellTokensV1(text){
 const out=[],documents=[];let at=0,word=null,drop=false;
 const push=()=>{if(word!==null){if(!drop)out.push(word);drop=false;word=null;}};
 const add=(value,quoted)=>{word??={word:"",subs:[],refs:[],quoted:false};word.word+=value;word.quoted||=quoted;};
 const positional=quoted=>{
  const found=/^\$(?:([0-9@*])|\{([0-9]+|[@*])\})/u.exec(text.slice(at,at+8));
  if(!found)return false;
  add("",false);word.refs.push({at:word.word.length,text:found[0],name:found[1]??found[2],quoted});add(found[0],false);at+=found[0].length;return true;
 };
 const closing=(open,close,from)=>{let depth=1,index=from;for(;index<text.length&&depth;index++){const char=text[index];if(char==="\\")index++;else if(char==="'"||char==='"'){for(index++;index<text.length&&text[index]!==char;index++)if(text[index]==="\\"&&char==='"')index++;}else if(char===open)depth++;else if(char===close)depth--;}return index;};
 const substitution=()=>{
  if(text[at]==="$"&&text[at+1]==="("){const end=closing("(",")",at+2);add("$()",false);word.subs.push(text.slice(at+2,end-1));at=end;return true;}
  if(text[at]==="`"){const end=text.indexOf("`",at+1),stop=end<0?text.length:end;add("$()",false);word.subs.push(text.slice(at+1,stop));at=stop+1;return true;}
  if(text[at]==="$"&&text[at+1]==="{"){const end=closing("{","}",at+2);add(text.slice(at,end),false);at=end;return true;}
  return false;
 };
 while(at<text.length){
  const char=text[at];
  if(char==="\\"){if(text[at+1]!=="\n")add(text[at+1]??"",true);at+=2;}
  else if(char==="'"){const end=text.indexOf("'",at+1),stop=end<0?text.length:end;add(text.slice(at+1,stop),true);at=stop+1;}
  else if(char==="$"&&text[at+1]==="'"){let index=at+2;for(;index<text.length&&text[index]!=="'";index++)if(text[index]==="\\")index++;add(text.slice(at+2,index).replace(/\\n/gu,"\n").replace(/\\(['\\])/gu,"$1"),true);at=index+1;}
  else if(char==='"'){add("",true);for(at++;at<text.length&&text[at]!=='"';){if(text[at]==="\\"){add('$`"\\'.includes(text[at+1])?text[at+1]:"\\"+(text[at+1]??""),true);at+=2;}else if(!positional(true)&&!substitution()){add(text[at],true);at++;}}at++;}
  else if(positional(false)||substitution());
  else if(char==="#"&&word===null){while(at<text.length&&text[at]!=="\n")at++;}
  else if(char===" "||char==="\t"){push();at++;}
  else if(char==="<"||char===">"||(char==="&"&&text[at+1]===">")){
   if(word!==null&&/^\d+$/u.test(word.word))word=null;else push();
   const operator=/^(?:<<<|<<-|<<|<&|>>|>&|>\||&>>|&>|<>|<|>)/u.exec(text.slice(at,at+3))[0];at+=operator.length;
   if(operator==="<<"||operator==="<<-"){const found=/^[ \t]*(["']?)\\?([A-Za-z_][\w-]*)\1/u.exec(text.slice(at,at+256));if(found){documents.push({end:found[2],tabs:operator==="<<-"});at+=found[0].length;}}else drop=true;
  }
  else if("\n;&|()".includes(char)){
   push();drop=false;
   const operator=/^(?:\n|;;&|;;|;&|;|&&|&|\|\||\|&|\||\(|\))/u.exec(text.slice(at,at+3))[0];at+=operator.length;out.push({operator});
   if(operator==="\n")for(const document of documents.splice(0)){
    const body=[];
    while(at<text.length){const end=text.indexOf("\n",at),stop=end<0?text.length:end,line=text.slice(at,stop);at=stop+1;if((document.tabs?line.replace(/^\t+/u,""):line)===document.end)break;body.push(line);}
    out.push({document:body.join("\n")});
   }
  }
  else{add(char,false);at++;}
 }
 push();
 return out;
}

/** ✂️ The commands a shell text really starts, as argument lists. A name the same text has defined as a function before is a stand-in and left out, unless something calls around it (a path, `command`, `env`, `xargs`, a child shell that does not get it); a function that runs its arguments hands them on. `inherited` are the exported functions a child `bash` gets. */
export function shellCommandsV1(text,inherited=new Map(),depth=0,params=null){
 const functions=new Map(inherited),exported=new Set(inherited.keys()),out=[],bodies=[];
 let words=[],braces=0,pending=null,cases=0,parens=0,shell=false;
 /** The words one word stands for once the arguments really passed (`params`, `$0` first) are filled in; inside a function body and for arguments not passed it stays as written. */
 const expand=part=>{
  if(!part.refs?.length||bodies.length||params===null)return [part];
  const given=value=>({word:value,subs:[],refs:[],quoted:true}),split=(value,quoted)=>quoted?[value]:value.split(/\s+/u).filter(Boolean);
  const [first]=part.refs;
  if(part.refs.length===1&&first.text===part.word){
   if(first.name==="@"||first.name==="*")return (first.quoted&&first.name==="*"?[params.slice(1).join(" ")]:params.slice(1).flatMap(value=>split(value,first.quoted))).map(given);
   const value=params[Number(first.name)];
   return value===undefined?[part]:split(value,first.quoted).map(given);
  }
  let out="",from=0;
  for(const ref of part.refs){const value=ref.name==="@"||ref.name==="*"?params.slice(1).join(" "):params[Number(ref.name)];out+=part.word.slice(from,ref.at)+(value??ref.text);from=ref.at+ref.text.length;}
  return [given(out+part.word.slice(from))];
 };
 const run=argv=>{
  while(argv.length&&!argv[0].quoted&&/^(?:[A-Za-z_]\w*\+?=.*|if|then|else|elif|fi|while|until|do|done|!|esac|coproc)$/u.test(argv[0].word))argv=argv.slice(1);
  if(!argv.length)return;
  const [name,...rest]=argv.map(part=>part.word);
  if(!bodies.length&&(name==="shift"||name==="set"&&(rest.includes("--")||/^[^-+]/u.test(rest[0]??""))))params=null;
  if(name==="$@"||name==="$*"){for(const body of bodies)functions.get(body.name).passes=true;return;}
  if(name==="export"&&rest[0]==="-f"||name==="declare"&&/^-[a-z]*(?:fx|xf)/u.test(rest[0]??"")){for(const each of rest.slice(1))exported.add(each);return;}
  if(name==="unset"&&rest[0]==="-f"){for(const each of rest.slice(1))functions.delete(each);return;}
  if(name==="eval"){if(depth<4)out.push(...shellCommandsV1(rest.join(" "),functions,depth+1,params));return;}
  const found=functions.get(name);
  if(found){if(found.passes)run(argv.slice(1));return;}
  const command=[name,...rest];
  command.inherited=new Map([...functions].filter(([each])=>exported.has(each)));
  shell=/(?:^|\/)(?:ba|da|z)?sh$/u.test(name);
  out.push(command);
 };
 const flush=()=>{
  for(const part of words)for(const sub of part.subs)if(depth<4)out.push(...shellCommandsV1(sub,functions,depth+1,params));
  if(words[0]?.word==="case"&&!words[0].quoted)cases++;
  else if(words[0]?.word==="function"&&words[1]){pending=words[1].word;}
  else run(words.flatMap(expand));
  words=[];
 };
 const tokens=shellTokensV1(String(text));
 for(let index=0;index<tokens.length;index++){
  const token=tokens[index];
  if(token.document!==undefined){if(shell&&depth<4)out.push(...shellCommandsV1(token.document,new Map(),depth+1));continue;}
  if(token.operator===undefined){
   if(!token.quoted&&token.word==="{"){flush();braces++;if(pending!==null){functions.set(pending,{passes:false});bodies.push({name:pending,braces});pending=null;}}
   else if(!token.quoted&&token.word==="}"){flush();if(bodies.at(-1)?.braces===braces)bodies.pop();braces--;}
   else{if(!token.quoted&&token.word==="esac"&&!words.length)cases--;words.push(token);}
   continue;
  }
  if(token.operator==="("&&words.length===1&&tokens[index+1]?.operator===")"){pending=words[0].word;words=[];index++;continue;}
  if(token.operator==="(")parens++;
  if(token.operator===")"){if(parens>0)parens--;else if(cases>0){words=[];continue;}}
  if(token.operator==="\n"&&pending!==null&&!words.length)continue;
  flush();
 }
 flush();
 return out;
}

/** 🌱️ The folders that are a test's own: the temporary folder of this process now and at its start, the scratch folders of the checkouts, and `handed`, the short folders the runner hands to tests. */
const ownFoldersV1=(checkouts,handed)=>[...new Set([tmpdir(),started,...handed,...checkouts.flatMap(root=>policy.own.map(part=>join(root,part)))].flatMap(path=>[resolve(path),physical(resolve(path))]))];
const below=(folders,path)=>folders.some(folder=>path===folder||path.startsWith(folder+sep));

/** 💿️ Whether a disk device belongs to an image below a temporary folder, by the read-only `hdiutil info -plist`; an unanswered question is a no. */
function ownDeviceV1(disk,program,context){
 const info=(context.run??spawnSync)(nameOf(program)==="hdiutil"?program:"hdiutil",["info","-plist"],{encoding:"utf8",timeout:10000,env:context.environment,maxBuffer:1<<26});
 return String(info.stdout??"").split("<key>image-path</key>").slice(1).some(image=>{
  const path=/<string>([^<]*)<\/string>/u.exec(image)?.[1];
  return path!==undefined&&below(context.folders,physical(path))&&new RegExp("<string>/dev/"+disk+"(?:s\\d+)*</string>","u").test(image);
 });
}

function confinedV1(read,program,words,context){
 const verb=(words[0]??"").toLowerCase();
 if(!words.length||read.includes(verb)||read.includes(verb+" "+(words[1]??"").toLowerCase()))return false;
 if(words.some(word=>/\$(?:[0-9@*]|\{(?:[0-9]+|[@*])\})/u.test(word)))return true;
 const operands=words.filter(word=>DEVICE.test(word)||IMAGE.test(word)||isAbsolute(word));
 if(!operands.length)return !policy.helps.includes(words.at(-1).toLowerCase());
 return !operands.every(word=>{const device=DEVICE.exec(word);return device?ownDeviceV1(device[1],program,context):below(context.folders,physical(resolve(context.cwd,word)));});
}

function changingV1(rule,program,words,context){
 const lower=words.map(word=>word.toLowerCase()),verb=lower.find(word=>!word.startsWith("-"));
 if(rule.always)return true;
 if(rule.confined)return confinedV1(rule.confined,program,words,context);
 if(rule.unlessFirst)return lower.length>0&&!rule.unlessFirst.includes(lower[0]);
 if(rule.unlessAny)return !lower.some(word=>rule.unlessAny.includes(word));
 if(rule.patterns){const encoded=words[lower.findIndex(word=>/^[-/]e(?:nc|ncodedcommand)?$/u.test(word))+1],text=[...words,lower.some(word=>/^[-/]e(?:nc|ncodedcommand)?$/u.test(word))?Buffer.from(encoded??"","base64").toString("utf16le"):""].join(" ");return patterns.some(pattern=>pattern.test(text));}
 return (rule.verbs?.includes(verb)??false)||lower.some(word=>(rule.words?.includes(word)??false)||(rule.starts?.some(start=>word.startsWith(start))??false))||rule.contains!==undefined&&words.some(word=>word.includes(rule.contains));
}

/** 🔎️ The listed changing commands an argument list amounts to, wrappers and shell texts followed. */
function changingCommandsV1(argv,context,depth=0){
 const inherited=argv.inherited;
 let [program,...words]=argv;
 while(program!==undefined&&policy.wrappers.includes(nameOf(program))){if(nameOf(program)==="command"&&/^-[vV]$/u.test(words[0]??""))return [];while(words.length&&/^(?:-.*|[A-Za-z_]\w*=.*|\d+(?:\.\d+)?[smhd]?)$/u.test(words[0]))words.shift();[program,...words]=words;}
 if(program===undefined||depth>3)return [];
 const name=nameOf(program);
 if(policy.shells.includes(name)){
  const at=words.findIndex(word=>/^(?:-[a-z]*c|\/c)$/iu.test(word));
  if(at<0||name!=="cmd"&&words.slice(0,at+1).some(word=>/^-[a-z]*n[a-z]*$/u.test(word)))return [];
  const text=name==="cmd"?words.slice(at+1).join(" "):words[at+1]??"";
  return shellCommandsV1(text,name==="bash"?inherited:undefined,0,name==="cmd"?null:words.slice(at+2)).flatMap(command=>changingCommandsV1(command,context,depth+1));
 }
 const rule=policy.programs[name];
 return rule&&changingV1(rule,program,words,context)?[{name,program,line:[program,...words].join(" ")}]:[];
}

const standInV1=(program,context)=>{
 const found=isAbsolute(program)?program:(context.environment.PATH??"").split(delimiter).map(folder=>join(folder,program)).find(path=>existsSync(path));
 return found!==undefined&&below(context.folders,physical(found));
};
const excepted=(command,context)=>policy.exceptions.some(row=>context.test.endsWith(row.test)&&row.programs.includes(command.name)&&Object.entries(row.environment??{}).every(([name,value])=>context.environment[name]===value)&&(!row.standIn||standInV1(command.program,context)));

/** 📍️ The test file that is at work: the innermost test file on the stack, else the program of this process. */
function testFileV1(){
 const test=/\/(?:🧪️tests|🧪️testing)\/|\.test\.[cm]?[jt]sx?$/u;
 for(const row of (new Error().stack??"").split("\n").slice(1)){
  const path=/(?:\(|at )((?:file:\/\/)?\/[^():]+)/u.exec(row)?.[1];
  if(path===undefined)continue;
  let decoded=path;try{decoded=decodeURIComponent(path.replace(/^file:\/\//u,""));}catch{}
  if(test.test(decoded)&&!decoded.includes("/🚧️fence/"))return decoded;
 }
 return process.versions.bun?globalThis.Bun.main:process.argv[1]??"?";
}

/** 🧯️ The refusal of the first listed changing command among `commands` (argument lists) that no exception names, in English and German; `undefined` when all of them may start. */
export function machineCommandRefusalV1(commands,{test,environment=process.env,cwd=process.cwd(),checkouts=[],own=[],run}={}){
 const context={environment,cwd,run,folders:undefined,test:undefined};
 for(const argv of commands){
  if(!argv.length)continue;
  Object.defineProperty(context,"folders",{configurable:true,get:()=>ownFoldersV1(checkouts,own)});
  const found=changingCommandsV1(Object.assign(argv.map(String),{inherited:argv.inherited}),context);
  if(!found.length)continue;
  context.test=test??testFileV1();
  const command=found.find(row=>!excepted(row,context));
  if(command===undefined)continue;
  const message=["en","de"].map(language=>policy.refused[language].replace("{test}",context.test).replace("{command}",command.line)).join("\n");
  return Object.assign(new Error(message),{code:"SEMIO_MACHINE_COMMAND",command:command.line,test:context.test});
 }
}

/** 📮️ The argument lists one call of `node:child_process` or `Bun.spawn` would start, a shell text split into its commands. */
export function startedCommandsV1(key,args){
 const options=args.find(argument=>argument&&typeof argument==="object"&&!Array.isArray(argument))??{},[first,second]=args;
 if(key==="fork")return [];
 if(key==="exec"||key==="execSync")return shellCommandsV1(String(first));
 const argv=Array.isArray(first)?first:typeof first==="string"?[first,...Array.isArray(second)?second:[]]:options.cmd??[];
 return options.shell?shellCommandsV1(argv.join(" ")):argv.length?[argv.map(String)]:[];
}
