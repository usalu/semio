import { discoverCatalogPackages, loadCatalogTaxonomy, registryCatalogInputView, declaredComponentKind } from "@semio-tech/repo-lib/inventory";
import { channelVersionDescriptorSourcesV1, pinnedChannelVersion, staleChannelDescribeOutputsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🔖️channel-version/🟦️.ts";
const root=process.cwd(), taxonomy=loadCatalogTaxonomy(), view=registryCatalogInputView(root,taxonomy), packages=discoverCatalogPackages(root,taxonomy,view), pin=pinnedChannelVersion(root);
const descriptors=channelVersionDescriptorSourcesV1(packages,view), stale=staleChannelDescribeOutputsV1(descriptors,pin);
const missing=packages.filter(p=>p.lang==="🦀️rust" && p.ownerRel.endsWith("/🧩️component") && declaredComponentKind(view.readText(p.manifestPath))!==undefined && view.kind(`${p.ownerRel}/🔣️.json`)===null).map(p=>p.ownerRel).sort();
console.log(JSON.stringify({pin,descriptors:descriptors.length,stale,missing},null,2));
