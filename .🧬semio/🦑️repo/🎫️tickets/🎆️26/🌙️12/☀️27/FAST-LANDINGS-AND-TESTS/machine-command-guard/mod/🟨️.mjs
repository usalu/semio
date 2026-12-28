import {spawnSync} from "node:child_process";
import {existsSync,realpathSync} from "node:fs";
import {tmpdir} from "node:os";
import {delimiter,isAbsolute,join,resolve,sep} from "node:path";
import policy from "./🔣️.json" with {type:"json"};

const DEVICE=/^(?:\/dev\/)?r?(disk\d+)(?:s\d+)*$/u,IMAGE=new RegExp("\\.(?:"+policy.images.join("|")+")$","iu"),started=tmpdir();
const patterns=(policy.programs.powershell.patterns??[]).map(pattern=>new RegExp(pattern,"iu"));
const physical=path=>{for(let head=path,tail=[];;){try{return join(realpathSync.native(head),...tail);}catch{}const at=head.lastIndexOf(sep);if(at<=0)return path;tail.unshift(head.slice(at+1));head=head.slice(0,at);}};

/** 🏷️ The name of a program without its folder, the Windows suffix and its letter case. */
const nameOf=program=>{const name=program.split(/[\\/]/u).at(-1).toLowerCase().replace(/\.(?:exe|cmd|bat)$/u,"");return policy.aliases[name]??name;};

/** ✂️ The commands a shell text names: its parts between separators, each as words without their quotes, without leading assignments and keywords. */
export function shellCommandsV1(text){
 return text.split(/[;&|\n()`{}]+|\$\(/u).map(part=>(part.match(/"(?:\\.|[^"\\])*"|'[^']*'|[^\s]+/gu)??[]).map(word=>word.replace(/^(["'])([\s\S]*)\1$/u,"$2"))).map(words=>{while(words.length&&/^(?:[A-Za-z_]\w*=.*|if|then|else|elif|while|until|do|!)$/u.test(words[0]))words.shift();return words;}).filter(words=>words.length);
}

/** 🌱️ The temporary folders of a test: the one of this process now and at its start, and the scratch folders of the checkouts. */
const ownFoldersV1=checkouts=>[...new Set([tmpdir(),started,...checkouts.flatMap(root=>policy.own.map(part=>join(root,part)))].flatMap(path=>[resolve(path),physical(resolve(path))]))];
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
 const operands=words.filter(word=>DEVICE.test(word)||IMAGE.test(word)||isAbsolute(word));
 return !operands.length||!operands.every(word=>{const device=DEVICE.exec(word);return device?ownDeviceV1(device[1],program,context):below(context.folders,physical(resolve(context.cwd,word)));});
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
 let [program,...words]=argv;
 while(program!==undefined&&policy.wrappers.includes(nameOf(program))){while(words.length&&/^(?:-.*|[A-Za-z_]\w*=.*|\d+(?:\.\d+)?[smhd]?)$/u.test(words[0]))words.shift();[program,...words]=words;}
 if(program===undefined||depth>3)return [];
 const name=nameOf(program);
 if(policy.shells.includes(name)){const at=words.findIndex(word=>/^(?:-[a-z]*c|\/c)$/iu.test(word));return at<0?[]:shellCommandsV1(words.slice(at+1).join(" ")).flatMap(command=>changingCommandsV1(command,context,depth+1));}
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
export function machineCommandRefusalV1(commands,{test,environment=process.env,cwd=process.cwd(),checkouts=[],run}={}){
 const context={environment,cwd,run,folders:undefined,test:undefined};
 for(const argv of commands){
  if(!argv.length)continue;
  Object.defineProperty(context,"folders",{configurable:true,get:()=>ownFoldersV1(checkouts)});
  const found=changingCommandsV1(argv.map(String),context);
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
 return options.shell?shellCommandsV1(argv.join(" ")):[argv.map(String)];
}
