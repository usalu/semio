//! 📦️ Exports Play's prepared Energy site under the registered root caller.
import {resolve} from "node:path";
import {Script} from "../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {preparedEnergySiteSelectionV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🟦️.ts";
import {readOwnedBuildInvocationV1} from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🟦️.ts";
import {withOwnedSiteBundleV1} from "./📦️owned-export.ts";
import {exportStaticSite} from "./🟦️.ts";

/** 🌐️ Publishes the exact prepared Energy bundle and its actual component descriptors. */
export class PreparedEnergySiteScript extends Script {
 async run(segments:string[]):Promise<void>{
  const argv=["dev","energy-site-export",...segments],selection=preparedEnergySiteSelectionV1(argv);
  if(!selection)throw Error("Prepared Energy site selection required");
  const original=readOwnedBuildInvocationV1(this.repoRoot,this.invocation,argv);
  if(original.buildMode!=="release")throw Error("Prepared Energy export requires its release Original");
  const source=process.env.SEMIO_SITE_SOURCE??this.repoRoot;
  const site=await withOwnedSiteBundleV1(this.repoRoot,"energy",this.invocation,bundle=>exportStaticSite(bundle,selection.destination,"energy",[source,this.repoRoot],selection.previous?resolve(selection.previous):undefined,"owned-bundle",source,selection.descriptors.map(folder=>resolve(folder))));
  console.log(`${site.folder}: ${site.count} files, ${site.bytes} bytes, first visit ${(site.firstVisit/1e6).toFixed(1)} MB`);
 }
}
