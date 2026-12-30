export type PostPublishPhase = "announce-start" | "announce-done" | "prune-start" | "prune-done" | "prune-skipped";
export type PostPublishOwner = Readonly<{ check:()=>void; progress?:(phase:PostPublishPhase)=>void|Promise<void> }>;

/** 📣 Reports completed boundaries while preserving the original owner cancellation. */
export async function postPublish(owner:PostPublishOwner, announce:()=>Promise<void>, prune:()=>Promise<unknown>):Promise<void> {
  const emit=async(phase:PostPublishPhase)=>{owner.check();await owner.progress?.(phase);owner.check();};
  await emit("announce-start");
  await announce();
  await emit("announce-done");
  await emit("prune-start");
  let skipped=false;
  try { await prune(); } catch { owner.check(); skipped=true; }
  await emit(skipped ? "prune-skipped" : "prune-done");
}
