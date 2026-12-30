import { classifyRequest } from "./privacy-classifier.mjs";
import { observeChildTargets, type Lane } from "./worker-cdp.ts";
import type { BrowserContext, Page } from "playwright";

/** 🕵️ Counts only sanitized request classes on the page and its dedicated worker targets. */
export async function observePrivacy(context: BrowserContext, page: Page, origin: string) {
  const cdp=await context.newCDPSession(page);
  const lane=cdp as unknown as Lane;
  const counts: Record<string,number>={};
  const setups=new Set<Promise<void>>();
  const errors:string[]=[];
  let total=0, dropped=0, workers=0, malformed=0;
  const collect=(which:string,url:unknown,method:unknown,channel="request")=>{
    if (++total>20000) { dropped++; return; }
    if (typeof url!=="string" || typeof method!=="string") { malformed++; return; }
    try {
      const row=classifyRequest(origin,url,method,channel);
      const key=[which,row.destination,row.action].join(":");
      counts[key]=(counts[key]??0)+1;
    } catch { malformed++; }
  };
  const observe=async (target:Lane, which:string)=>{
    target.on("Network.requestWillBeSent",event=>collect(which,event.request?.url,event.request?.method));
    target.on("Network.webSocketCreated",event=>collect(which,event.url,"GET","socket"));
    target.on("Network.webTransportCreated",event=>collect(which,event.url,"GET","transport"));
    await target.send("Network.enable",{maxPostDataSize:0});
  };
  try {
    await observe(lane,"page");
    const children=await observeChildTargets(lane,async child=>{ workers++; await observe(child,"worker"); },setups,errors);
    let stopped=false;
    return async ()=>{
      if(stopped) throw Error("Privacy observer already closed");
      stopped=true;
      await Promise.all([...setups]);
      try { await children.close(); } catch { errors.push("close"); }
      try { await cdp.detach(); } catch { errors.push("detach"); }
      const disallowed=Object.entries(counts).reduce((sum,[key,count])=>{
        const [,destination,action]=key.split(":");
        return sum + (destination==="external" || destination==="other-loopback" || destination==="invalid" || action==="unsafe" ? count : 0);
      },0);
      return {counts,total,dropped,workers,malformed,observationErrors:errors.length,disallowed};
    };
  } catch {
    await cdp.detach().catch(()=>undefined);
    throw Error("Privacy observer could not start");
  }
}
