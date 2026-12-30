import { createHash } from "node:crypto";
import { staticPath } from "./offline-worker-draft.mjs";
const hex=/^[a-f0-9]{64}$/;
/** 🪪️ Ticket-only admission of a release-owned verified receipt and its explicit core URL aliases. */
export function receiptAliases({ origin, receipt, receiptBytes, cores }) {
  if (new URL(origin).origin!==origin || !receipt || !staticPath(receipt.url) || !receipt.url.endsWith("%F0%9F%A7%BE%EF%B8%8Freceipt.json") || !hex.test(receipt.sha256) || receiptBytes.byteLength > 65536 || receiptBytes.byteLength !== receipt.length || createHash("sha256").update(receiptBytes).digest("hex") !== receipt.sha256) throw Error("unverified receipt");
  const parsed=JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(receiptBytes));
  if(parsed.schema!=="semio.plugin.component-receipt/v1" || !hex.test(parsed.wasmSha256) || !Array.isArray(cores) || cores.length===0) throw Error("invalid receipt");
  const entries=new Map(), directory=receipt.url.slice(0,receipt.url.lastIndexOf("/")+1);
  for(const item of cores){
    if(!staticPath(item.url) || !item.url.startsWith(directory) || item.url.slice(directory.length).includes("/") || !/\.core\d*\.wasm\.gz\.bin$/.test(item.url) || !hex.test(item.sha256) || !Number.isSafeInteger(item.length) || item.length<0 || entries.has(item.url)) throw Error("invalid core metadata");
    entries.set(item.url,item);
  }
  const tag=parsed.wasmSha256.slice(0,32);
  return {
    componentTag:tag,
    resolve(request) {
      let url;try{url=new URL(request)}catch{return null}
      if(url.origin!==origin || url.hash) return null;
      if(url.pathname===receipt.url && !url.search) return receipt;
      const entry=entries.get(url.pathname);
      if(!entry || url.search!==`?h=${tag}`) return null;
      return entry;
    }
  };
}
