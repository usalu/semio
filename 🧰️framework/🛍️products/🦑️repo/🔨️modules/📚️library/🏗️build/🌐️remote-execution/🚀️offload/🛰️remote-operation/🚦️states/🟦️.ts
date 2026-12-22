import {REMOTE_OPERATION_POLICY_V1 as policy,remoteEtaTextV1,remoteOperationTextV1} from "../📐️policy/🟦️.ts";

/** 🚦️ The live state of an offloaded run: preparing here, waiting for a worker, accepted, waiting on the worker, preparing on the worker, running, returning the result, and the three ends.
 * @see ../🧬️schema/🔣️.json `States` */
export type RemoteStateV1=(typeof policy.states.states)[number];

/** 🗒️ A state a worker writes into the one output stream before its child runs (`[state] {json}` per line): which state, which step and the numbers or words that belong to it. */
export type RemoteStateNoteV1=Readonly<{state:"waiting-on-worker"|"preparing-on-worker"|"running";step:string;fields?:Readonly<Record<string,string|number>>}>;

/** 📣️ One told state with its elapsed time and its text in both languages; `heartbeat` marks a state that did not change and is told again so the elapsed time moves. */
export type RemoteStateEventV1=Readonly<{state:RemoteStateV1;worker:string|null;step:string|null;fields:Readonly<Record<string,string|number>>;from:RemoteStateV1|null;elapsedMilliseconds:number;sinceMilliseconds:number;heartbeat:boolean;en:string;de:string}>;

/** 🔌️ How a worker hands a state note to the one output stream: the note and the identity of the request it belongs to. */
export type RemoteStateNotePortV1=(note:RemoteStateNoteV1,who:Readonly<{nonce:string;origin:string}>)=>void;

/** 🎛️ The tracker of one run: fed with the phases, the scheduler waits, the acceptance, the output pieces and the progress the client already reports, it tells every state change once and every `heartbeatSeconds` again. */
export type RemoteStatesV1=Readonly<{phase(name:string):void;waiting(reasons:readonly string[],seconds:number):void;accepted(worker:string):void;output(text:string):string;progress(progress:Readonly<{done:number;total:number|null;ratePerMinute?:number|null;etaSeconds?:number|null}>):void;finish(outcome:"done"|"failed",reason?:string):void;cancel():boolean;tick():void;current():RemoteStateV1}>;

const states=policy.states,TERMINAL=new Set<string>(states.terminal),KNOWN=new Set<string>(states.states);

/** ✍️ The line a worker writes for one state note. */
export const remoteStateNoteLineV1=(note:RemoteStateNoteV1):string=>states.notePrefix+JSON.stringify(note)+"\n";

const elapsedText=(language:"en"|"de",milliseconds:number):string=>{
 const seconds=Math.floor(milliseconds/1000);
 return seconds<60?remoteOperationTextV1(language,"state.elapsed.seconds",{seconds}):remoteOperationTextV1(language,"state.elapsed.minutes",{minutes:Math.floor(seconds/60),seconds:seconds%60});
};

/** 🚦️ Creates the tracker. `abort` is the cancel path of the run (called once by `cancel`); `now` is the clock. */
export function createRemoteStatesV1(input:Readonly<{operation:string;emit:(event:RemoteStateEventV1)=>void;abort?:()=>void;now?:()=>number}>):RemoteStatesV1{
 const now=input.now??Date.now,began=now(),rules=states.rules.map(rule=>({...rule,expression:new RegExp(rule.pattern,"u")}));
 let state:RemoteStateV1=states.states[0]!,worker:string|null=null,step:string|null=null,fields:Record<string,string|number>={phase:"start"},since=began,told=began,ended=false,buffer="",seen=false;
 const text=(language:"en"|"de",from:RemoteStateV1|null):string=>{
  const unknown=remoteOperationTextV1(language,"state.worker-unknown"),named=worker??unknown;
  const rate=fields.rate===undefined?"":remoteOperationTextV1(language,"line.rate",{rate:fields.rate}),eta=fields.eta===undefined?"":remoteOperationTextV1(language,"line.eta",{eta:remoteEtaTextV1(Number(fields.eta))});
  const progress=fields.done===undefined?"":remoteOperationTextV1(language,fields.total===undefined?"state.progress-open":"state.progress",{done:fields.done,total:fields.total??0,rate,eta});
  const why=step===null?"":remoteOperationTextV1(language,`step.${step}`,{...fields,detail:String(fields.detail??"")});
  const body=remoteOperationTextV1(language,`state.${state}`,{phase:remoteOperationTextV1(language,`phase.${String(fields.phase??"start")}`),reasons:fields.reasons===undefined||fields.reasons===""?"":": "+String(fields.reasons),worker:named,why,progress,reason:String(fields.reason??remoteOperationTextV1(language,"state.no-reason")),from:from===null?"":remoteOperationTextV1(language,`state.from.${from}`)});
  return remoteOperationTextV1(language,"state.line",{elapsed:elapsedText(language,now()-began),operation:input.operation,text:body});
 };
 const tell=(heartbeat:boolean,from:RemoteStateV1|null=null):void=>{
  const at=now();told=at;
  input.emit(Object.freeze({state,worker,step,fields:Object.freeze({...fields}),from,elapsedMilliseconds:at-began,sinceMilliseconds:at-since,heartbeat,en:text("en",from),de:text("de",from)}));
 };
 const change=(next:RemoteStateV1,nextStep:string|null,nextFields:Record<string,string|number>):void=>{
  if(ended)return;
  const same=next===state&&nextStep===step&&JSON.stringify(nextFields)===JSON.stringify(fields);
  if(same)return;
  if(next!==state)since=now();
  state=next;step=nextStep;fields=nextFields;tell(false);
 };
 const apply=(row:Readonly<{state:string;step:string;fields:Record<string,string|number>}>):void=>{if(KNOWN.has(row.state)&&!TERMINAL.has(row.state)&&(worker!==null||row.state==="running"))change(row.state as RemoteStateV1,row.step,row.fields);};
 const line=(raw:string):boolean=>{
  if(raw.startsWith(states.notePrefix)){
   seen=true;
   try{const note=JSON.parse(raw.slice(states.notePrefix.length)) as RemoteStateNoteV1;apply({state:note.state,step:note.step,fields:{...note.fields}});}catch{}
   return true;
  }
  for(const rule of rules){
   const found=rule.expression.exec(raw);
   if(found===null)continue;
   const values:Record<string,string|number>={};
   rule.groups.forEach((name,at)=>{values[name]=Number(found[at+1]);});
   apply({state:rule.state,step:rule.step,fields:values});
   return false;
  }
  if(state==="accepted"&&!seen&&raw.trim()!=="")change("running",null,{});
  return false;
 };
 tell(false);
 return Object.freeze({
  phase(name){const next=(states.phaseStates as Readonly<Record<string,string>>)[name];if(next===undefined||ended)return;change(next as RemoteStateV1,null,next==="waiting-for-worker"?{phase:name,reasons:""}:{phase:name});},
  waiting(reasons,seconds){if(ended)return;worker=null;change("waiting-for-worker",null,{phase:"execution",reasons:reasons.join("; "),seconds});},
  accepted(name){if(ended)return;worker=name;seen=false;change("accepted",null,{});},
  output(piece){
   buffer+=piece;const kept:string[]=[],rows=buffer.split("\n");buffer=rows.pop()!;
   for(const row of rows)if(!line(row))kept.push(row);
   return kept.length===0?"":kept.join("\n")+"\n";
  },
  progress(progress){if(ended||worker===null)return;change("running",null,{done:progress.done,...progress.total===null?{}:{total:progress.total},...progress.ratePerMinute==null?{}:{rate:progress.ratePerMinute},...progress.etaSeconds==null?{}:{eta:progress.etaSeconds}});},
  finish(outcome,reason){if(ended)return;const from=state;if(outcome==="failed")fields={reason:reason??""};else fields={};state=outcome;step=null;since=now();ended=true;void from;tell(false);},
  cancel(){if(ended)return false;const from=state;state="cancelled";step=null;fields={};since=now();ended=true;tell(false,from);input.abort?.();return true;},
  tick(){if(ended)return;if(now()-told>=states.heartbeatSeconds*1000)tell(true);},
  current:()=>state,
 });
}

/** 🙈️ Whether `repo fleet run` prints an event: the lines the command already writes for the acceptance, the wait in the scheduler, the progress and the end stay as they are, so a state change they cover is not told twice; a heartbeat is always told, so the elapsed time moves in every state. */
export const remoteStateShownV1=(event:RemoteStateEventV1):boolean=>event.heartbeat||!(event.state==="accepted"||event.state==="done"||event.state==="failed"||event.state==="waiting-for-worker"&&event.fields.reasons!==undefined&&event.fields.reasons!==""||event.state==="running"&&event.fields.done!==undefined);
