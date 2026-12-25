"""⏳️ Wires the history retry into the staged TypeScript twin."""
import pathlib
root = pathlib.Path(__file__).parent / "stage/tree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
f = root / "🔁️replica/🟦️.ts"; s = f.read_text()
def swap(old, new):
    global s
    assert s.count(old) == 1, (s.count(old), old[:80]); s = s.replace(old, new)
swap('type ReplayV1=Readonly<{verdict:"replay"|"retry";head:FleetManifestEntryV1|null;later?:true}>;',
'''type ReplayV1=Readonly<{verdict:"replay"|"retry";head:FleetManifestEntryV1|null;later?:true;undecided?:true}>;
type ReplayCandidateV1=Readonly<{path:string;sha256:string;file:string;head:FleetManifestEntryV1|undefined}>;

/** ⏳️ The paths of a replica the committed history could not decide about, with the time of their next question (`HistoryRetryPolicy`). */
const historyRetries=new WeakMap<ReplicaV1,Map<string,HistoryRetryV1>>();

/** 📣️ States the files that wait for an unreadable history as one finding once their questions failed often enough, and ends it when none is left; a file that is gone waits for nothing. */
async function reportHistoryV1(replica:ReplicaV1,retries:Map<string,HistoryRetryV1>):Promise<void>{
 const stuck:string[]=[];
 for(const [path,row] of retries)if(historyReportedV1(row)){if(await lstat(absolute(replica.settings.worktree,path)).catch(()=>undefined)===undefined)retries.delete(path);else stuck.push(path);}
 if(stuck.length===0){if(replica.noted.has("blocked:history-unreadable"))resolved(replica,"blocked:history-unreadable");return;}
 const first=stuck.sort()[0]!,{attempts}=retries.get(first)!;
 noteOnce(replica,"blocked:history-unreadable",{event:"blocked",reason:"history-unreadable",count:stuck.length,message:`${stuck.length} files are not published because the committed history of git cannot be read here (first ${first}, asked ${attempts} times): git objects are missing or git is too slow; the question is repeated with growing pauses / ${stuck.length} Dateien werden nicht veröffentlicht, weil die festgeschriebene Geschichte von git hier nicht lesbar ist (zuerst ${first}, ${attempts}-mal gefragt): git-Objekte fehlen oder git ist zu langsam; die Frage wird in wachsenden Abständen wiederholt`});
}''')
swap(' const answers=new Map<string,ReplayV1>(),candidates:{path:string;sha256:string;file:string;head:FleetManifestEntryV1|undefined}[]=[];\n',
' const candidates:ReplayCandidateV1[]=[];\n')
swap(''' if(candidates.length===0)return answers;
 const headless=candidates.filter(''',
''' const retries=historyRetries.get(replica)??new Map<string,HistoryRetryV1>(),now=replica.settings.now();
 if(candidates.length===0&&retries.size===0)return new Map();
 historyRetries.set(replica,retries);
 const waiting=candidates.filter(candidate=>!historyDueV1(retries.get(candidate.path),now)),held=new Set(waiting.map(candidate=>candidate.path));
 const answers=await askHistoryV1(replica,candidates.filter(candidate=>!held.has(candidate.path)),signal);
 if(signal?.aborted!==true)for(const {entry} of slice){
  if(held.has(entry.path))continue;
  const answer=answers.get(entry.path);
  if(answer?.undecided===true)retries.set(entry.path,historyFailedV1(retries.get(entry.path),now));
  else if(answer?.later!==true)retries.delete(entry.path);
 }
 for(const path of held)answers.set(path,{verdict:"retry",head:null,later:true});
 await reportHistoryV1(replica,retries);
 return answers;
}

/** 🧬️ The questions of one `replayLookupV1` round to git and the journal; \x60undecided\x60 marks a hold that only the committed history can end. */
async function askHistoryV1(replica:ReplicaV1,candidates:ReplayCandidateV1[],signal?:AbortSignal):Promise<Map<string,ReplayV1>>{
 const answers=new Map<string,ReplayV1>();
 if(candidates.length===0)return answers;
 const headless=candidates.filter(''')
swap('''answers.set(candidate.path,{verdict:"retry",head:null});
 }
 if(candidates.length===0)return answers;
 if(candidates.length>BLIND''','''answers.set(candidate.path,{verdict:"retry",head:null,...found?.verdict==="hold"?{}:{undecided:true}});
 }
 if(candidates.length===0)return answers;
 if(candidates.length>BLIND''')
swap('''  if(verdict!=="publish")answers.set(candidate.path,{verdict,head:head??null});''','''  if(verdict!=="publish")answers.set(candidate.path,{verdict,head:head??null,...verdict==="retry"&&git==="error"?{undecided:true}:{}});''')
anchor = 'import {BLIND_PUT_POLICY_V1,'
assert s.count(anchor) == 1
s = s.replace(anchor, 'import {historyDueV1,historyFailedV1,historyReportedV1,type HistoryRetryV1} from "../🎣️tiers/⏳️history-retry/🟦️.ts";\n' + anchor)
f.write_text(s)
