import {meshAssetTransportUrl,type MeshDeliveryCatalog} from "@semio-tech/assets/mesh";

/** 🥽️ Resolves a public mesh identity or accepts its exact catalog-owned delivery path. */
export function meshWorkerTransportUrlV1(url:string,catalog:MeshDeliveryCatalog):string {
  if(!url.startsWith("/mesh/")) return url;
  const publicAsset=catalog.find(entry=>entry.url===url), deliveryAsset=catalog.find(entry=>`/mesh/${entry.path}`===url);
  if(publicAsset&&deliveryAsset&&publicAsset.path!==deliveryAsset.path) throw new Error(`Ambiguous mesh transport: ${url}`);
  if(deliveryAsset) return url;
  return meshAssetTransportUrl(url,catalog);
}
