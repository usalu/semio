/** 🧵 Serialize whole session operations until each worker cleanup has settled. */
export class EarlierPropertySessionGate {
 readonly #maxPending: number;
 #tail: Promise<void> = Promise.resolve();
 #controllers = new Set<AbortController>();
 #closed = false;
 constructor(maxPending: number) {
  if (!Number.isSafeInteger(maxPending) || maxPending < 1) throw Error("ifc.session.invalid-limit");
  this.#maxPending = maxPending;
 }
 run<T>(signal: AbortSignal, task: (owned: AbortSignal) => Promise<T>): Promise<T> {
  if (this.#closed) return Promise.reject(Error("ifc.session.retired"));
  if (!signal || typeof signal.addEventListener !== "function") return Promise.reject(Error("ifc.session.invalid-signal"));
  if (signal.aborted) return Promise.reject(signal.reason);
  if (this.#controllers.size >= this.#maxPending) return Promise.reject(Error("ifc.session.busy"));
  const controller = new AbortController();
  const forward = () => controller.abort(signal.reason);
  signal.addEventListener("abort",forward,{once:true});
  this.#controllers.add(controller);
  if (signal.aborted) forward();
  let started=false,rejectQueued!:(reason:unknown)=>void;
  const canceled=new Promise<never>((_,reject)=>{rejectQueued=reject;});
  const queuedCancel=()=>{if(!started)rejectQueued(controller.signal.reason);};
  controller.signal.addEventListener("abort",queuedCancel,{once:true});
  if(controller.signal.aborted)queuedCancel();
  const job = this.#tail.then(async()=>{
   started=true;
   if (this.#closed) throw Error("ifc.session.retired");
   controller.signal.throwIfAborted();
   return await task(controller.signal);
  });
  this.#tail = job.then(()=>{},()=>{});
  const cleanup = () => {signal.removeEventListener("abort",forward);controller.signal.removeEventListener("abort",queuedCancel);this.#controllers.delete(controller);};
  const settled=job.then(value=>{cleanup();return value;},error=>{cleanup();throw error;});
  return Promise.race([settled,canceled]);
 }
 cancelAll(): void {
  for (const controller of this.#controllers) controller.abort(new DOMException("Canceled","AbortError"));
 }
 retire(): void {
  if (this.#closed) return;
  this.#closed = true;
  for (const controller of this.#controllers) controller.abort(new DOMException("Retired","AbortError"));
 }
}
