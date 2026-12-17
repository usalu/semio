import allowed from "../../📐️model/🧬️schema/🔣️allowed-values.json" with {type:"json"};
import {currentAgentSessionV1,findAgentSessionWorktreeV1} from "../../../../../🔨️modules/🏃️process/🪪️agent-sessions/🌿️current/🟦️.ts";
import {Blockers,BlockerError,CATEGORIES,DECISIONS,PRIORITIES,SEVERITIES,STATUSES,SUGGESTION_KINDS,SUGGESTION_SCOPES,VOCABULARIES,listed,listing,nowMs,origin,valueJson,type Blocker,type Environment,type Warning,warningRow} from "../🟦️.ts";

export type Sinks={out(text:string):void;err(text:string):void};
export type CommandOptions={cwd:string;environment:Environment;sinks:Sinks;now?:()=>number;root?:string};
type Parsed={flags:Map<string,string[]>;switches:Set<string>;positional:string[]};
class Refusal extends Error{}

const both=(english:string,german:string):string=>`${english} / ${german}`;
const refuse=(message:string):never=>{throw new Refusal(message);};
const wire=(raw:string):string=>raw.trim().replace(/-/gu,"_").toUpperCase();
const names=(vocabulary:readonly string[]):string=>vocabulary.join(", ");
const closed=(vocabulary:readonly string[],or:string):string=>vocabulary.length>1?`${vocabulary.slice(0,-1).join(", ")} ${or} ${vocabulary.at(-1)}`:names(vocabulary);
const HELP=(english:string,german:string):string=>`${english} | ${german}`;

const IDENTITY=[["client","Agent client","Agent-Client"],["llm","Model","Modell"],["agent","Acting agent (default: the agent session)","Handelnder Agent (Standard: die Agenten-Sitzung)"],["ticket","Ticket YY/MM/DD/SLUG (default: SEMIO_TICKET_DIR)","Ticket YY/MM/DD/SLUG (Standard: SEMIO_TICKET_DIR)"]] as const;
const SET=(vocabulary:readonly string[]):string=>HELP(closed(vocabulary,"or"),closed(vocabulary,"oder"));
type Verb={summary:readonly [string,string];positional:boolean;identity:boolean;flags:readonly (readonly [string,string,string])[];repeated?:readonly string[];booleans?:readonly (readonly [string,string,string])[]};
const VERBS:Readonly<Record<string,Verb>>={
 report:{summary:["Report a blocker, workaround or friction and keep working","Blocker, Umgehung oder Reibung melden und weiterarbeiten"],positional:true,identity:true,repeated:["evidence"],flags:[
  ["summary","One line: what blocks","Eine Zeile: was blockiert"],["severity",closed(SEVERITIES,"or"),closed(SEVERITIES,"oder")],["category",closed(CATEGORIES,"or"),closed(CATEGORIES,"oder")],
  ["suggestion","One line: the long-term fix, not the workaround","Eine Zeile: die langfristige Lösung, nicht die Umgehung"],["suggestion-kind",closed(SUGGESTION_KINDS,"or"),closed(SUGGESTION_KINDS,"oder")],
  ["scope",`${closed(SUGGESTION_SCOPES,"or")} (local: this machine or task, fleet: every worker profits)`,`${closed(SUGGESTION_SCOPES,"oder")} (local: diese Maschine oder Aufgabe, fleet: jeder Worker profitiert)`],
  ["area","Path or module","Pfad oder Modul"],["detail","Longer description","Längere Beschreibung"],["evidence","Path or command that shows it (repeatable)","Pfad oder Befehl, der es zeigt (wiederholbar)"],["goal","Goal id","Ziel-ID"]]},
 confirm:{summary:["Confirm that a known blocker happened again","Bestätigen, dass ein bekannter Blocker erneut auftrat"],positional:true,identity:true,flags:[["note","What happened this time","Was diesmal passiert ist"]]},
 triage:{summary:["Decide on a blocker as coordinator","Als Koordinator über einen Blocker entscheiden"],positional:true,identity:true,flags:[
  ["decision",closed(DECISIONS,"or"),closed(DECISIONS,"oder")],["priority",`${closed(PRIORITIES,"or")} (required for accepted)`,`${closed(PRIORITIES,"oder")} (für accepted erforderlich)`],
  ["duplicate-of","Blocker id this one duplicates","Blocker-ID, die dieser dupliziert"],["note","Why","Warum"]]},
 resolve:{summary:["Mark a blocker as fixed","Einen Blocker als behoben markieren"],positional:true,identity:true,flags:[["resolution","What fixed it","Was es behoben hat"]]},
 list:{summary:["List the ranked blockers","Die gerankten Blocker auflisten"],positional:false,identity:false,flags:[
  ["status",`Only this status: ${closed(STATUSES,"or")}`,`Nur dieser Status: ${closed(STATUSES,"oder")}`],["category",closed(CATEGORIES,"or"),closed(CATEGORIES,"oder")],
  ["origin","Only blockers seen on this origin","Nur auf diesem Ursprung gesehene Blocker"],["limit","Maximum number of blockers (0 = unlimited)","Höchstzahl der Blocker (0 = unbegrenzt)"]],booleans:[["all","Include rejected, duplicate and resolved blockers","Auch abgelehnte, doppelte und gelöste Blocker einbeziehen"]]},
 show:{summary:["Show one blocker","Einen Blocker anzeigen"],positional:true,identity:false,flags:[]},
};

function helpOf(name:string):string{
 const verb=VERBS[name]!,rows=[...verb.flags,...verb.identity?IDENTITY:[],...verb.booleans??[]].map(([flag,english,german])=>`  --${flag.padEnd(16)} ${HELP(english,german)}`);
 return [`${verb.summary[0]} | ${verb.summary[1]}`,"",`Usage: 📜️script.ts ${name}${verb.positional?" [id]":""} [flags]`,...rows.length===0?[]:["","Flags:",...rows,`  --${"json".padEnd(16)} ${HELP("Emit the schema rows as JSON","Die Schema-Zeilen als JSON ausgeben")}`]].join("\n");
}
function rootHelp():string{
 return [HELP("Fleet blocker reports: report, confirm, triage, resolve and rank blockers","Blocker-Meldungen der Flotte: melden, bestätigen, triagieren, lösen und ranken"),"","Usage: 📜️script.ts <command> [flags]","","Commands:",...Object.entries(VERBS).map(([name,verb])=>`  ${name.padEnd(20)} ${verb.summary[0]} | ${verb.summary[1]}`)].join("\n");
}

function parse(verb:Verb,args:readonly string[]):Parsed{
 const flags=new Map<string,string[]>(),switches=new Set<string>(),positional:string[]=[];
 const valued=new Set([...verb.flags.map(([name])=>name),...verb.identity?IDENTITY.map(([name])=>name):[],"format"]);
 const boolean=new Set(["json","help",...(verb.booleans??[]).map(([name])=>name),...verb.identity?[...allowed.llms,...allowed.clients]:[]]);
 for(let index=0;index<args.length;index++){
  const argument=args[index]!;
  if(argument==="--"){positional.push(...args.slice(index+1));break;}
  if(!argument.startsWith("--")||argument==="--"){positional.push(argument);continue;}
  const equals=argument.indexOf("="),name=argument.slice(2,equals<0?undefined:equals);
  if(valued.has(name)){
   const value=equals>=0?argument.slice(equals+1):args[++index];
   if(value===undefined)return refuse(`flag needs an argument: --${name}`);
   flags.set(name,[...flags.get(name)??[],value]);
  }else if(boolean.has(name)&&equals<0)switches.add(name);
  else return refuse(`unknown flag: --${name}`);
 }
 return {flags,switches,positional};
}

const text=(parsed:Parsed,flag:string):string=>parsed.flags.get(flag)?.at(-1)??"";
const present=(value:string|undefined):string|undefined=>value===undefined||value.trim()===""?undefined:value;
const required=(parsed:Parsed,flag:string,hint:string):string=>present(text(parsed,flag))??refuse(both(`missing --${flag} (${hint})`,`--${flag} fehlt (${hint})`));
const identifier=(parsed:Parsed):string=>parsed.positional[0]!==undefined&&parsed.positional[0]!==""?parsed.positional[0]:refuse(both("missing blocker id","Blocker-ID fehlt"));
const vocabularyValue=(field:string,raw:string):string=>{const spelled=wire(raw),lowered=spelled.toLowerCase();if(!VOCABULARIES[field]!.includes(lowered))throw BlockerError.unknown(field,spelled,VOCABULARIES[field]!);return lowered;};
const vocabularyOf=(parsed:Parsed,flag:string,slugs:readonly string[]):string=>text(parsed,flag)||slugs.find(slug=>parsed.switches.has(slug))||"";

/** 🎫️ A ticket reference as `YY/MM/DD/SLUG`, read from either spelling (`26/12/17/SLUG` or `🎆️26/🌙️12/☀️17/SLUG`). */
export function ticketReference(input:string):string{
 const invalid=():never=>{throw new Error(both(`ticket "${input}" is not YY/MM/DD/SLUG`,`Ticket "${input}" ist nicht YY/MM/DD/SLUG`));};
 const segments=input.replace(/\\/gu,"/").trim().replace(/^\/+|\/+$/gu,"").split("/");
 if(segments.length<4)return invalid();
 const read=(segment:string,prefix:string):number=>{const digits=segment.startsWith(prefix)?segment.slice(prefix.length):segment;return /^[+-]?\d+$/u.test(digits)?Number(digits):invalid();};
 const year=read(segments[0]!,"\u{1F386}️"),month=read(segments[1]!,"\u{1F319}️"),day=read(segments[2]!,"☀️"),slug=segments.slice(3).join("/");
 const parts=slug.split("/");
 if(slug===""||year<0||year>=100||month<1||month>12||day<1||day>31||parts.some(part=>part===""||/\s/u.test(part)))return invalid();
 return [year,month,day].map(value=>String(value).padStart(2,"0")).join("/")+`/${slug}`;
}
const ticketOfDirectory=(directory:string,tickets="\u{1F3AB}️tickets/"):string|undefined=>{
 const trimmed=directory.replace(/\\/gu,"/").replace(/\/+$/u,""),at=trimmed.lastIndexOf(tickets);
 if(at<0)return undefined;
 try{return ticketReference(trimmed.slice(at+tickets.length));}catch{return undefined;}
};
const ticketOf=(explicit:string|undefined,environment:Environment):string|undefined=>present(explicit)!==undefined?ticketReference(explicit!.trim()):environment.SEMIO_TICKET_DIR===undefined?undefined:ticketOfDirectory(environment.SEMIO_TICKET_DIR);

const clipped=(value:string,width:number):string=>{const flat=value.split(/\s+/u).filter(part=>part!=="").join(" "),points=[...flat];return points.length<=width?flat:`${points.slice(0,width-1).join("")}…`;};
const fixed1=(value:number):string=>{const scaled=value*10,floor=Math.floor(scaled);return scaled-floor===0.5?((floor%2===0?floor:floor+1)/10).toFixed(1):value.toFixed(1);};
const columns=(cells:readonly string[]):string=>`${cells[0]!.padStart(3)}  ${cells[1]!.padEnd(16)} ${cells[2]!.padEnd(9)} ${cells[3]!.padEnd(4)} ${cells[4]!.padEnd(9)} ${cells[5]!.padEnd(13)} ${cells[6]!.padStart(5)} ${cells[7]!.padStart(4)} ${cells[8]!.padStart(7)}  ${cells[9]}`;

/** 📊️ The human table of ranked blockers, one block per blocker with its suggestion below; the header names every column in English and German. */
export function table(rows:readonly Blocker[]):string[]{
 if(rows.length===0)return [both("no blockers","keine Blocker")];
 const lines=[columns(["#","ID","STATUS","PRI","SEVERITY","CATEGORY","SEEN","ORIG","SCORE","SUMMARY"]),columns(["","","STATUS","PRIO","SCHWERE","KATEGORIE","GES.","URSP","PKT","TEXT"])];
 rows.forEach((row,index)=>{
  lines.push(columns([String(index+1),clipped(row.id,16),row.status,row.priority??"",row.severity,row.category,`${row.confirmations+1}x`,String(row.origins.length),fixed1(row.score),clipped(row.summary,90)]));
  const linked=[row.triageTicket,row.ticket].find(ticket=>ticket!==undefined&&ticket!=="");
  lines.push(`${"".padStart(5)}↳ [${row.suggestion.scope}/${row.suggestion.kind}] ${clipped(row.suggestion.summary,100)}${linked===undefined?"":`  (${linked})`}`);
 });
 return lines;
}

function agentOf(root:string,options:CommandOptions,explicit:string|undefined,client:string|undefined):string{
 const named=present(explicit);
 if(named!==undefined)return named;
 try{const id=currentAgentSessionV1({environment:options.environment,worktree:root}).agent.id;if(id!=="")return id;}catch{}
 return client!==undefined&&client!==""?client:"agent";
}

/** 🖥️ Runs one `repo blocker` verb (`report`, `confirm`, `triage`, `resolve`, `list`, `show`) with the flags, the answers and the refusals of the Rust command, for a machine whose installed `repo` is too old to know the verb; answers the exit code. @see ../🧬️schema/🔣️.json */
export function runBlockerCommand(args:readonly string[],options:CommandOptions):number{
 const {sinks}=options,line=(value:string):void=>sinks.out(`${value}\n`);
 try{
  const name=args[0];
  if(name===undefined||name==="--help"||name==="help"){line(rootHelp());return 0;}
  const verb=VERBS[name];
  if(verb===undefined)return refuse(`Unknown subcommand "${name}" of "blocker". Known subcommands: ${Object.keys(VERBS).join(", ")}. Run "repo blocker --help".`);
  const parsed=parse(verb,args.slice(1));
  if(parsed.switches.has("help")){line(helpOf(name));return 0;}
  if(name==="show"||verb.positional)if(parsed.positional.length>1)refuse(`accepts at most 1 arg(s), received ${parsed.positional.length}`);
  const root=options.root??findAgentSessionWorktreeV1(options.cwd)??refuse(both(`not inside a checkout (no .git or .🧬semio above ${options.cwd})`,`nicht in einem Checkout (kein .git oder .🧬semio oberhalb von ${options.cwd})`));
  const format=text(parsed,"format"),json=parsed.switches.has("json")||format==="json",environment=options.environment,now=options.now??nowMs;
  const blockers=new Blockers(root,origin(root,environment)),emit=(value:unknown):void=>line(valueJson(value));
  const field={report:"blockerReport",confirm:"blockerConfirm",triage:"blockerTriage",resolve:"blockerResolve",list:"blockers",show:"blocker"}[name]!;
  const identity=()=>{
   const client=present(vocabularyOf(parsed,"client",allowed.clients)),llm=present(vocabularyOf(parsed,"llm",allowed.llms)),agent=agentOf(root,options,text(parsed,"agent"),client);
   return {agent,...client===undefined?{}:{client},...llm===undefined?{}:{llm}};
  };
  const show=(row:Blocker):void=>{if(json)emit(row);else table([row]).forEach(line);};
  const guarded=<T>(run:()=>T):T=>{try{return run();}catch(error){if(error instanceof Error&&!(error instanceof Refusal))throw new Refusal(`graphql errors: [${field}: ${error.message}]`);throw error;}};
  if(name==="report"){
   const summary=present(text(parsed,"summary"))??present(parsed.positional[0])??refuse(both("missing --summary (one line: what blocks)","--summary fehlt (eine Zeile: was blockiert)"));
   const severity=required(parsed,"severity",names(SEVERITIES)),category=required(parsed,"category",names(CATEGORIES)),suggestion=required(parsed,"suggestion",both("one line: the long-term fix","eine Zeile: die langfristige Lösung"));
   const kind=required(parsed,"suggestion-kind",names(SUGGESTION_KINDS)),scope=required(parsed,"scope",names(SUGGESTION_SCOPES));
   const who=identity(),outcome=guarded(()=>blockers.report({...who,at:now(),summary,category:vocabularyValue("category",category),severity:vocabularyValue("severity",severity),suggestion:{summary:suggestion,kind:vocabularyValue("suggestion.kind",kind),scope:vocabularyValue("suggestion.scope",scope)},evidence:parsed.flags.get("evidence")??[],...["area","detail","goal"].reduce((members,flag)=>text(parsed,flag)===""?members:{...members,[flag]:text(parsed,flag)},{}),...(ticket=>ticket===undefined?{}:{ticket})(ticketOf(text(parsed,"ticket"),environment))}));
   if(json){emit(outcome);return 0;}
   line(outcome.confirmedExisting?both(`confirmed existing blocker ${outcome.blocker.id}`,`bestehenden Blocker ${outcome.blocker.id} bestätigt`):both(`reported blocker ${outcome.blocker.id}`,`Blocker ${outcome.blocker.id} gemeldet`));
   table([outcome.blocker]).forEach(line);
   if(outcome.similar.length>0){line(both("similar open blockers (confirm one with `repo blocker confirm <id>` if it is the same):","ähnliche offene Blocker (mit `repo blocker confirm <id>` bestätigen, falls derselbe):"));table(outcome.similar).forEach(line);}
   return 0;
  }
  if(name==="confirm"){const id=identifier(parsed),who=identity();show(guarded(()=>blockers.confirm({...who,at:now(),blocker:id,...text(parsed,"note")===""?{}:{note:text(parsed,"note")},...(ticket=>ticket===undefined?{}:{ticket})(ticketOf(text(parsed,"ticket"),environment))})));return 0;}
  if(name==="triage"){
   const id=identifier(parsed),decision=required(parsed,"decision",names(DECISIONS)),who=identity();
   show(guarded(()=>blockers.triage({...who,at:now(),blocker:id,decision:vocabularyValue("decision",decision),...text(parsed,"priority")===""?{}:{priority:vocabularyValue("priority",text(parsed,"priority"))},...text(parsed,"duplicate-of")===""?{}:{duplicateOf:text(parsed,"duplicate-of")},...text(parsed,"ticket")===""?{}:{ticket:ticketReference(text(parsed,"ticket").trim())},...text(parsed,"note")===""?{}:{note:text(parsed,"note")}})));
   return 0;
  }
  if(name==="resolve"){const id=identifier(parsed),resolution=required(parsed,"resolution",both("what fixed it","was es behoben hat")),who=identity();show(guarded(()=>blockers.resolve({...who,at:now(),blocker:id,resolution,...(ticket=>ticket===undefined?{}:{ticket})(ticketOf(text(parsed,"ticket"),environment))})));return 0;}
  if(name==="show"){
   const id=identifier(parsed),found=guarded(()=>{try{return blockers.show(id,now());}catch(error){if(error instanceof BlockerError&&error.key==="not-found")return undefined;throw error;}});
   if(found===undefined)return refuse(both(`blocker ${id} not found`,`Blocker ${id} nicht gefunden`));
   show(found);return 0;
  }
  const status=text(parsed,"status"),limitText=text(parsed,"limit");
  if(limitText!==""&&!/^[+-]?\d+$/u.test(limitText))refuse(`invalid integer for --limit: ${limitText}`);
  const listing_=guarded(()=>blockers.list({...status===""?{}:{status:[vocabularyValue("status",status)]},...text(parsed,"category")===""?{}:{category:vocabularyValue("category",text(parsed,"category"))},...text(parsed,"origin")===""?{}:{origin:text(parsed,"origin")}},now()));
  const found=listed(listing_.blockers,parsed.switches.has("all")||status!=="",Math.max(0,Number(limitText||0)));
  if(json){line(valueJson(listing(found,listing_.warnings)));return 0;}
  table(found).forEach(line);
  listing_.warnings.map(warningRow).forEach(warning=>line(`! ${warning.origin} #${warning.sequence}: ${warning.message}`));
  return 0;
 }catch(error){
  if(error instanceof Refusal){sinks.err(`${error.message}\n`);return 1;}
  throw error;
 }
}
export type {Warning};
