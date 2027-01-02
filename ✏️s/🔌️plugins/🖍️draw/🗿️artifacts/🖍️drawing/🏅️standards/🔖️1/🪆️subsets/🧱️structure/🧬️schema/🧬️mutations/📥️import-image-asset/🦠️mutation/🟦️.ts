import {DrawingAssetsOwner,type DrawingAssets,type DrawingImageAsset,type DrawingLayerNode} from "../../../../../✳️any/🧬️schema/🟦️.ts";
/** 📥️ Image admission owns one validated asset and its sparse inverse. */
export interface ImportImageAsset {readonly assetId:string;readonly asset:DrawingImageAsset}
export interface AssetDocument {readonly assets:DrawingAssets;readonly layers:readonly DrawingLayerNode[]}
export function importImageAssetDiff(snapshot:AssetDocument,mutation:ImportImageAsset):{entries:Record<string,DrawingImageAsset>} {
  const {assetId,asset}=mutation;
  if(!assetId||new TextEncoder().encode(assetId).length>4096||Object.hasOwn(snapshot.assets,assetId)||!Number.isInteger(asset.width)||!Number.isInteger(asset.height)||asset.width<=0||asset.height<=0||asset.width>16384||asset.height>16384||asset.width*asset.height>50331648||!/^[0-9a-f]{64}$/.test(asset.source.hash)||asset.source.data.length===0||asset.source.data.length>34952536||(asset.mediaType!=="image/png"&&asset.mediaType!=="image/jpeg"&&asset.mediaType!=="image/webp"))throw new Error("Invalid or occupied drawing image asset / Ungültige oder belegte Bildressource");
  return {entries:{[assetId]:structuredClone(asset)}};
}
export function foldImageAssetDelta<T extends AssetDocument>(snapshot:T,delta:{readonly entries:Readonly<Record<string,DrawingImageAsset|null>>}):T {
  const changed=new Map(Object.entries(delta.entries));function* entries(){for(const[id,asset]of DrawingAssetsOwner.entries(snapshot.assets)){const next=changed.get(id);if(next===undefined)yield[id,asset]as const;else if(next!==null)yield[id,structuredClone(next)]as const;changed.delete(id);}for(const[id,asset]of changed)if(asset!==null)yield[id,structuredClone(asset)]as const;}const assets=DrawingAssetsOwner.fromEntriesCold(entries());return {...snapshot,assets};
}
