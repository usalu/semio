import { createHash } from "node:crypto";
import { constants } from "node:fs";
import { copyFile,mkdir,mkdtemp,realpath,rm,writeFile } from "node:fs/promises";
import { dirname,join } from "node:path";
import { readSitePromotionCandidateV1,SITE_MANIFEST,sitePromotionReceiptTextV1 } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/📤️publication/🟦️.ts";
import { closeStaticSite,serveStaticSite } from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";

/** 🌐️ Runs the acceptance callback against a private copy of the exact native Pages candidate. */
export async function withReceiptSiteV1<T>(candidate:string,receiptSha256:string,scratch:string,signal:AbortSignal,run:(origin:string)=>Promise<T>):Promise<T>{
  signal.throwIfAborted();
  const source=await realpath(candidate);
  const view=await readSitePromotionCandidateV1(source,receiptSha256,signal);
  const longestPath=view.files.reduce((longest,entry)=>Math.max(longest,entry.path.length),SITE_MANIFEST.length);
  if(join(scratch,"native-pages-XXXXXX").length+1+longestPath>256)throw Error("Native Pages acceptance path exceeds 256 UTF-16 code units");
  await mkdir(scratch,{recursive:true});
  const snapshot=await mkdtemp(join(scratch,"native-pages-"));
  try{
    for(const entry of view.files){
      signal.throwIfAborted();
      const path=join(snapshot,entry.path);
      await mkdir(dirname(path),{recursive:true});
      await copyFile(join(source,entry.path),path,constants.COPYFILE_EXCL|constants.COPYFILE_FICLONE);
    }
    const receipt=sitePromotionReceiptTextV1(view.files);
    const pin=createHash("sha256").update(receipt).digest("hex");
    await writeFile(join(snapshot,SITE_MANIFEST),receipt,{flag:"wx",signal});
    const snapshotView=await readSitePromotionCandidateV1(snapshot,pin,signal);
    if(snapshotView.files.length!==view.files.length)throw Error("Native Pages snapshot roster differs");
    signal.throwIfAborted();
    const {server,origin}=await serveStaticSite(snapshot);
    try{signal.throwIfAborted();return await run(origin);}
    finally{await closeStaticSite(server);}
  }finally{await rm(snapshot,{recursive:true,force:true});}
}

/** 🚪️ Selects an existing development server or one receipt-pinned release candidate. */
export function parseJourneySiteV1(segments:readonly string[]){
  const value=(flag:string)=>{
    const at=segments.indexOf(flag);
    if(at===-1)return undefined;
    const argument=segments[at+1];
    if(segments.lastIndexOf(flag)!==at||!argument||argument.startsWith("--"))throw Error("One value required for "+flag);
    return argument;
  };
  const serveUrl=value("--serve"),candidate=value("--candidate"),receiptSha256=value("--receipt-sha256");
  if(serveUrl!==undefined&&candidate===undefined&&receiptSha256===undefined)return {mode:"serve" as const,serveUrl};
  if(serveUrl===undefined&&candidate!==undefined&&receiptSha256!==undefined&&/^[a-f0-9]{64}$/u.test(receiptSha256))return {mode:"candidate" as const,candidate,receiptSha256};
  throw Error("Select --serve <url> or --candidate <folder> --receipt-sha256 <digest>");
}
