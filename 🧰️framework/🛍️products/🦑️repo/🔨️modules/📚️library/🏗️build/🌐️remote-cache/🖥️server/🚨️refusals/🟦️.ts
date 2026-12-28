/** 🚨️ The kind of answer that refused work: `capacity` is a 507 (the store or its volume is full); every other kind is a 503 named by what held it: `busy` (the server holds its ceiling of concurrent requests), `peer` (one machine holds its share), `bulk` (uploads hold theirs), `write` (writes hold theirs, the rest is kept for reads), `background` (background traffic holds its share while gate and offload traffic runs), `queue` (the waiting queue is full) and `memory` (the buffers of the exchanges in flight hold the memory budget of the server), `unauthorized` is a 401 (no accepted credential), `outdated` a 422 (a unit built under an output contract no current machine reads), so a refusal rate says which limit to move and a flood from one machine is never read as a full server. */
export type RemoteCacheRefusalKindV1="capacity"|"busy"|"peer"|"bulk"|"write"|"background"|"queue"|"memory"|"volume-healing"|"unauthorized"|"outdated";
export const REMOTE_CACHE_REFUSAL_KINDS_V1:readonly RemoteCacheRefusalKindV1[]=["capacity","busy","peer","bulk","write","background","queue","memory","volume-healing","unauthorized","outdated"];

/** 🧾️ Counts the refusals of a server and says so in the log: the first of a window at once, then one line per window with the count of that window, the total since the start, the machines that were refused most in it (the third argument of `record`, at most `RANKED_PEERS` of them) and the detail of the latest, English and German in one line, so a refusal rate and who causes it can be read from the server log of any hour. */
export type RemoteCacheRefusalLogV1=Readonly<{record(kind:RemoteCacheRefusalKindV1,detail?:string,peer?:string):void;total(kind:RemoteCacheRefusalKindV1):number;flush():void}>;

const TEXTS={
 capacity:{en:"refused {count} write(s) with 507 in the last {seconds} s ({total} since start): {detail}",de:"{count} Schreibvorgang/-vorgänge in den letzten {seconds} s mit 507 abgelehnt ({total} seit dem Start): {detail}"},
 busy:{en:"refused {count} request(s) with 503 busy in the last {seconds} s ({total} since start): all slots of the ceiling run",de:"{count} Anfrage(n) in den letzten {seconds} s mit 503 ausgelastet abgelehnt ({total} seit dem Start): alle Plätze der Obergrenze laufen"},
 peer:{en:"refused {count} request(s) with 503 busy (one machine holds its share) in the last {seconds} s ({total} since start)",de:"{count} Anfrage(n) in den letzten {seconds} s mit 503 ausgelastet (ein Rechner belegt seinen Anteil) abgelehnt ({total} seit dem Start)"},
 bulk:{en:"refused {count} upload(s) with 503 busy (uploads hold their share) in the last {seconds} s ({total} since start)",de:"{count} Upload(s) in den letzten {seconds} s mit 503 ausgelastet (Uploads belegen ihren Anteil) abgelehnt ({total} seit dem Start)"},
 write:{en:"refused {count} write(s) with 503 busy (writes hold their share, the rest is kept for reads) in the last {seconds} s ({total} since start)",de:"{count} Schreibvorgang/-vorgänge in den letzten {seconds} s mit 503 ausgelastet (Schreibvorgänge belegen ihren Anteil, der Rest bleibt für Lesezugriffe) abgelehnt ({total} seit dem Start)"},
 background:{en:"refused {count} request(s) with 503 busy (background traffic holds its share while gate and offload traffic runs) in the last {seconds} s ({total} since start)",de:"{count} Anfrage(n) in den letzten {seconds} s mit 503 ausgelastet (Hintergrundverkehr belegt seinen Anteil, solange Gate- und Offload-Verkehr läuft) abgelehnt ({total} seit dem Start)"},
 queue:{en:"refused {count} request(s) with 503 busy (the queue is full) in the last {seconds} s ({total} since start)",de:"{count} Anfrage(n) in den letzten {seconds} s mit 503 ausgelastet (die Warteschlange ist voll) abgelehnt ({total} seit dem Start)"},
 "volume-healing":{en:"refused {count} write(s) with 503 volume-healing in the last {seconds} s ({total} since start): the volume of the host store is not mounted, nothing is written to the plain directory",de:"{count} Schreibvorgang/-vorgänge in den letzten {seconds} s mit 503 volume-healing abgelehnt ({total} seit dem Start): das Volume des Rechnerspeichers ist nicht eingehaengt, nichts wird in das einfache Verzeichnis geschrieben"},
 unauthorized:{en:"refused {count} request(s) with 401 in the last {seconds} s ({total} since start), the latest: {detail}",de:"{count} Anfrage(n) in den letzten {seconds} s mit 401 abgelehnt ({total} seit dem Start), zuletzt: {detail}"},
 outdated:{en:"refused {count} result(s) of an outdated output contract with 422 in the last {seconds} s ({total} since start), the latest: {detail}",de:"{count} Ergebnis(se) mit veraltetem Ausgabevertrag in den letzten {seconds} s mit 422 abgelehnt ({total} seit dem Start), zuletzt: {detail}"},
 memory:{en:"refused {count} sealed exchange(s) with 503 busy (the memory budget is held) in the last {seconds} s ({total} since start)",de:"{count} versiegelte(n) Austausch(e) in den letzten {seconds} s mit 503 ausgelastet (das Speicherbudget ist belegt) abgelehnt ({total} seit dem Start)"},
} as const;
const RANKED_PEERS=3,RANKING={en:"most from: ",de:"am meisten von: "} as const;

/** 🏗️ Builds the log: `report` receives each line, `intervalMilliseconds` is the length of a window (the first refusal after a quiet window is reported at once, the rest of the window is summed up in the next line), `now` the clock. */
export function createRemoteCacheRefusalLogV1(options:Readonly<{report:(line:string)=>void;intervalMilliseconds:number;now?:()=>number}>):RemoteCacheRefusalLogV1{
 const now=options.now??Date.now,zero=():Record<RemoteCacheRefusalKindV1,number>=>({capacity:0,busy:0,peer:0,bulk:0,write:0,background:0,queue:0,memory:0,"volume-healing":0,unauthorized:0,outdated:0}),totals=zero(),pending=zero(),details:Partial<Record<RemoteCacheRefusalKindV1,string>>={},reportedAt:Record<RemoteCacheRefusalKindV1,number|undefined>={capacity:undefined,busy:undefined,peer:undefined,bulk:undefined,write:undefined,background:undefined,queue:undefined,memory:undefined,"volume-healing":undefined,unauthorized:undefined,outdated:undefined},peers=new Map<RemoteCacheRefusalKindV1,Map<string,number>>();
 const ranking=(kind:RemoteCacheRefusalKindV1,language:"en"|"de"):string=>{const rows=[...peers.get(kind)?.entries()??[]].sort((left,right)=>right[1]-left[1]||(left[0]<right[0]?-1:1)).slice(0,RANKED_PEERS);return rows.length===0?"":` (${RANKING[language]}${rows.map(([peer,count])=>`${peer} x ${count}`).join(", ")})`;};
 const say=(kind:RemoteCacheRefusalKindV1,at:number):void=>{
  const count=pending[kind];if(count===0)return;
  const since=reportedAt[kind],seconds=Math.max(1,Math.round((since===undefined?0:at-since)/1000)),fill=(language:"en"|"de"):string=>TEXTS[kind][language].replace("{count}",String(count)).replace("{seconds}",String(since===undefined?0:seconds)).replace("{total}",String(totals[kind])).replace("{detail}",details[kind]??"")+ranking(kind,language);
  pending[kind]=0;reportedAt[kind]=at;
  const line=`${fill("en")} / ${fill("de")}`;peers.delete(kind);
  try{options.report(line);}catch{}
 };
 return Object.freeze({
  record(kind,detail,peer){
   const at=now();totals[kind]++;pending[kind]++;if(detail!==undefined)details[kind]=detail;
   if(peer!==undefined&&peer!==""){let rows=peers.get(kind);if(rows===undefined){rows=new Map();peers.set(kind,rows);}rows.set(peer,(rows.get(peer)??0)+1);}
   const since=reportedAt[kind];
   if(since===undefined||at<since||at-since>=options.intervalMilliseconds)say(kind,at);
  },
  total:kind=>totals[kind],
  flush(){const at=now();for(const kind of REMOTE_CACHE_REFUSAL_KINDS_V1)say(kind,at);},
 });
}
