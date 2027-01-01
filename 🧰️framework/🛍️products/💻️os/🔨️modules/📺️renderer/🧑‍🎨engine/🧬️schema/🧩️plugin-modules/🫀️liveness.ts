import schema from "./🔣️.json" with {type:"json"};

const policy=schema["x-semio-admission"];

/** 🫀️ Bounds each descriptor read while allowing healthy payload progress. */
export async function withDescriptorLivenessV1<T>(
  read:(signal:AbortSignal,progress:()=>void)=>Promise<T>,
  owner?:AbortSignal,
):Promise<T> {
  owner?.throwIfAborted();
  const controller=new AbortController();
  const abort=()=>controller.abort(owner?.reason);
  const expire=()=>controller.abort(Error("plugin-catalog-invalid: descriptor read timed out"));
  owner?.addEventListener("abort",abort,{once:true});
  let idle:ReturnType<typeof setTimeout>;
  const progress=()=>{
    clearTimeout(idle);
    if(!controller.signal.aborted)idle=setTimeout(expire,policy.descriptorReadIdleMilliseconds);
  };
  idle=setTimeout(expire,policy.descriptorReadIdleMilliseconds);
  const maximum=setTimeout(expire,policy.descriptorReadMaximumMilliseconds);
  let onAbort:()=>void=()=>{};
  const cancelled=new Promise<never>((_,reject)=>{
    onAbort=()=>reject(controller.signal.reason);
    controller.signal.addEventListener("abort",onAbort,{once:true});
  });
  try {
    return await Promise.race([cancelled,Promise.resolve().then(()=>{
      controller.signal.throwIfAborted();
      return read(controller.signal,progress);
    })]);
  } finally {
    clearTimeout(idle);
    clearTimeout(maximum);
    owner?.removeEventListener("abort",abort);
    controller.signal.removeEventListener("abort",onAbort);
  }
}
