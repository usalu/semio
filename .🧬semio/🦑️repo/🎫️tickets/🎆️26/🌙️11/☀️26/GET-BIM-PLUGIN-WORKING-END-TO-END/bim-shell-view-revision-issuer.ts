const VIEW_REVISION_ISSUER_ENABLED = false;
const MAX_REVISION = 0xffffffffffffffffn;
type Scope = Readonly<{spaceId:string;documentId:string}>;
type Entry = {session:object;clientInstanceId:string;scope:Scope};
type Context = Readonly<{runtimeKey:string;entry:Entry;worker:object;openings:{current:ReadonlyMap<string,Entry>};workerRef:{current:object|null};sessionRef:{current:object|null};gate:{busy():boolean;hasPending():boolean}}>;
type Cursor = {revision:bigint;session:object;worker:object;client:string;space:string;document:string;runtimeKey:string};
const cursors = new WeakMap<Entry,Cursor>();
/** 🪪 Issues only against the exact admitted opening and its settled, adopted primary owner. */
export function issuePrimaryViewRevisionV1<T>(context:Context,read:()=>T,post:(view:T,revision:string)=>void):boolean {
  if (!VIEW_REVISION_ISSUER_ENABLED) return false;
  const {entry,worker,runtimeKey,gate}=context,scope=entry.scope,session=entry.session,client=entry.clientInstanceId;
  if (!scope || !runtimeKey || !client || !scope.spaceId || !scope.documentId) return false;
  const space=scope.spaceId,document=scope.documentId;
  const current=()=>context.openings.current.get(runtimeKey)===entry && context.workerRef.current===worker && context.sessionRef.current===session && entry.session===session && entry.clientInstanceId===client && entry.scope===scope && entry.scope.spaceId===space && entry.scope.documentId===document && !gate.busy() && !gate.hasPending();
  if (!current()) return false;
  const prior=cursors.get(entry);
  if (prior && (prior.runtimeKey!==runtimeKey || prior.session!==session || prior.worker!==worker || prior.client!==client || prior.space!==space || prior.document!==document)) return false;
  const view=read();
  if (!current()) return false;
  const revision=(prior?.revision ?? 0n)+1n;
  if (revision>MAX_REVISION) return false;
  cursors.set(entry,{revision,session,worker,client,space,document,runtimeKey});
  post(view,revision.toString());
  return true;
}
