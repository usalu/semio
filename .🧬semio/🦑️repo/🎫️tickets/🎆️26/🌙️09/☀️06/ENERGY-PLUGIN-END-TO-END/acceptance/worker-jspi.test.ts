import {expect, test} from "bun:test";
import cases from "./startup-matrix-policy.json";
import {probeStartupWorker} from "./worker-jspi.ts";

test("module-worker probe returns its reply and always releases the worker and URL", async () => {
  const originalWorker=globalThis.Worker, create=URL.createObjectURL, revoke=URL.revokeObjectURL;
  let terminated=0, revoked=0, mode="reply", source: Blob | undefined;
  const options = {timeoutMs: 100, ...cases.deflate};
  class FakeWorker {
    onmessage: ((event: {data: unknown}) => void) | null = null;
    onerror: ((event: {message: string}) => void) | null = null;
    onmessageerror: (() => void) | null = null;
    constructor(url:string,options:{type:string}) {
      expect(url).toBe("blob:probe"); expect(options.type).toBe("module");
      if(mode==="construct") throw new Error("constructor refused");
      queueMicrotask(()=>{
        if(mode==="reply") this.onmessage?.({data:{suspending:true,promising:true,deflate:true}});
        if(mode==="error") this.onerror?.({message:"worker failed"});
        if(mode==="messageerror") this.onmessageerror?.();
      });
    }
    terminate(){terminated++;}
  }
  try {
    globalThis.Worker=FakeWorker as unknown as typeof Worker;
    URL.createObjectURL=blob=>{source=blob; return "blob:probe";};
    URL.revokeObjectURL=url=>{expect(url).toBe("blob:probe"); revoked++;};
    expect(await probeStartupWorker(options)).toEqual({suspending:true,promising:true,deflate:true});
    const script = await source!.text();
    for (const row of cases.worker) {
      let reply: unknown;
      const self={postMessage:(value:unknown)=>{reply=value;}};
      const wasm={Suspending:row.suspending?()=>{}:undefined,promising:row.promising?()=>{}:undefined};
      const generated = new Function("self", "WebAssembly", "DecompressionStream", "return " + script);
      await generated(self, wasm, row.deflate ? DecompressionStream : undefined);
      expect(reply).toEqual({suspending:row.suspending,promising:row.promising,deflate:row.deflate});
    }
    mode="error"; await expect(probeStartupWorker(options)).rejects.toThrow("worker failed");
    mode="messageerror"; await expect(probeStartupWorker(options)).rejects.toThrow("unreadable message");
    mode="timeout"; await expect(probeStartupWorker({...options, timeoutMs: 5})).rejects.toThrow("timed out");
    mode="construct"; await expect(probeStartupWorker(options)).rejects.toThrow("constructor refused");
    expect([terminated,revoked]).toEqual([4,5]);
  } finally {globalThis.Worker=originalWorker; URL.createObjectURL=create; URL.revokeObjectURL=revoke;}
});
