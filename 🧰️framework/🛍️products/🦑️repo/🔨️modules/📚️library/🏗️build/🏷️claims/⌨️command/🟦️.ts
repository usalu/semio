import{handleTextV1}from"../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{CATALOG_LANGUAGES_V1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import{currentAgentSessionV1}from"../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🪪️agent-sessions/🟦️.ts";
import{resolveLanguageV1}from"../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🗣️language/🟦️.ts";
import{checkClaimV1,claimFilesV1,claimVerdictTextV1,listClaimsV1,readClaimEventsV1,releaseClaimsV1,validClaimAgentV1,claimInputRefusalTextV1,type ClaimDirectoriesV1,type ClaimVerdictV1}from"../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import{CLAIM_COMMAND_POLICY_V1,CLAIM_COMMAND_TEXTS_V1,claimAgentNameV1,claimFactsV1,claimPathFromInputV1,claimRowTextV1,claimStoreV1,claimTicketV1,type ClaimCommandLanguageV1}from"../🟦️.ts";

/** 🔌️ What `repo claim` touches besides the checkout: output, environment, working directory, clock, the agent name and the claims folders; tests replace them. */
export type ClaimCommandContextV1=Readonly<{environment:NodeJS.ProcessEnv;write:(line:string)=>void;cwd?:string;now?:()=>number;agent?:string;directories?:ClaimDirectoriesV1}>;

type Parsed=Readonly<{values:Readonly<Record<string,string>>;switches:ReadonlySet<string>;positional:readonly string[]}>;

const failure=(language:ClaimCommandLanguageV1,key:string,values:Record<string,string|number>={}):Error=>new Error(handleTextV1(CLAIM_COMMAND_TEXTS_V1,key,language,values));

function parse(args:readonly string[],language:ClaimCommandLanguageV1):Parsed{
 const values:Record<string,string>={},switches=new Set<string>(),positional:string[]=[],policy=CLAIM_COMMAND_POLICY_V1;
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--"){positional.push(...args.slice(index+1));break;}
  if(!argument.startsWith("--")){positional.push(argument);continue;}
  const equals=argument.indexOf("="),name=argument.slice(2,equals<0?undefined:equals);
  if(policy.valued.includes(name)){const value=equals>=0?argument.slice(equals+1):args[++index];if(value===undefined||value==="")throw failure(language,"option.value",{option:"--"+name});values[name]=value;}
  else if(policy.plain.includes(name)&&equals<0)switches.add(name);
  else throw failure(language,"option.unknown",{option:argument});
 }
 return{values,switches,positional};
}

const verdictRow=(verdict:ClaimVerdictV1)=>({path:verdict.path,granted:verdict.granted,reason:verdict.reason,...verdict.holder===undefined?{}:{holder:verdict.holder},...verdict.heldPath===undefined?{}:{heldPath:verdict.heldPath}});

/** 🚪️ Dispatches `repo claim add|release|list|who`: an agent claims the files it is about to edit (`add`, exit 1 when another agent holds one of them), frees them (`release`, `--fixed` when the edit landed), sees every live claim (`list`) or asks who edits a path (`who`). The agent is `--agent`, else the agent of the session; the claims are shared through the fleet store, so agents on other machines see them.
 * @see ../🧪️tests/🟦️.ts */
export async function runClaimCommandV1(root:string,args:readonly string[],context:ClaimCommandContextV1):Promise<number>{
 const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],context.environment).language as ClaimCommandLanguageV1,say=(key:string,values:Record<string,string|number>={})=>handleTextV1(CLAIM_COMMAND_TEXTS_V1,key,language,values);
 const[command,...rest]=args;
 if(command===undefined||!CLAIM_COMMAND_POLICY_V1.subcommands.includes(command))throw failure(language,"usage");
 const{values,switches,positional}=parse(rest,language),json=switches.has("json"),now=context.now??Date.now,cwd=context.cwd??process.cwd(),directories=context.directories??await claimStoreV1(root,context.environment),skipped=directories.skipped;
 if(skipped!==undefined&&!json)context.write(say("store.skipped",{reason:skipped[language]}));
 const name=claimAgentNameV1(values.agent??context.agent??currentAgentSessionV1({environment:context.environment}).agent.id),out=(value:unknown)=>context.write(JSON.stringify(value,null,2));
 if(values.agent!==undefined&&!validClaimAgentV1(values.agent))throw new Error(claimInputRefusalTextV1("invalid-agent",values.agent,language));
 if(command==="list"){
  if(positional.length>0)throw failure(language,"usage");
  const state=listClaimsV1(directories,now()),events=readClaimEventsV1(directories.read).events;
  if(json)out({version:1,claims:state.claims.map(claim=>({path:claim.path,agent:claim.agent,atMs:claim.atMs,...claimFactsV1(events,claim)})),conflicts:state.conflicts,...skipped===undefined?{}:{skipped}});
  else if(state.claims.length===0)context.write(say("list.empty"));
  else for(const claim of state.claims)context.write(claimRowTextV1(claim,events,now(),language));
  return 0;
 }
 if(positional.length===0)throw failure(language,"paths.required");
 const paths=positional.map(input=>{const path=claimPathFromInputV1(root,cwd,input);if(path===undefined)throw failure(language,"path.outside",{path:input});return path;});
 if(command==="add"){
  const ticket=claimTicketV1(context.environment),verdicts=claimFilesV1(directories,{agent:name,paths,...ticket===undefined?{}:{ticket},...values.note===undefined?{}:{note:values.note}},{now});
  const events=readClaimEventsV1(directories.read).events,state=listClaimsV1(directories,now());
  const text=(verdict:ClaimVerdictV1)=>{const held=state.claims.find(claim=>claim.agent===verdict.holder&&claim.path===verdict.heldPath);return claimVerdictTextV1(verdict,{nowMs:now(),...held===undefined?{}:claimFactsV1(events,held)},language);};
  if(json)out({version:1,agent:name,verdicts:verdicts.map(verdictRow),...skipped===undefined?{}:{skipped}});else for(const verdict of verdicts)context.write(text(verdict));
  return verdicts.every(verdict=>verdict.granted)?0:1;
 }
 if(command==="release"){
  const done=new Set(releaseClaimsV1(directories,{agent:name,paths,kind:switches.has("fixed")?"fixed":"released"},{now}));
  if(json)out({version:1,agent:name,released:paths.filter(path=>done.has(path)),held:paths.filter(path=>!done.has(path)),...skipped===undefined?{}:{skipped}});
  else for(const path of paths)context.write(done.has(path)?say("released",{agent:name,path}):say("release.none",{agent:name,path}));
  return 0;
 }
 const state=listClaimsV1(directories,now()),events=readClaimEventsV1(directories.read).events,rows=paths.map(path=>{
  const verdict=checkClaimV1(state,name,path),held=state.claims.find(claim=>claim.agent===verdict.holder&&claim.path===verdict.heldPath);
  return{verdict,text:verdict.reason==="granted"?say("who.nobody",{path}):claimVerdictTextV1(verdict,{nowMs:now(),...held===undefined?{}:claimFactsV1(events,held)},language)};
 });
 if(json)out({version:1,agent:name,verdicts:rows.map(row=>verdictRow(row.verdict)),...skipped===undefined?{}:{skipped}});else for(const row of rows)context.write(row.text);
 return 0;
}
