/** 📥️ Font asset admission owns one validated asset and its sparse inverse. */
import type {DrawingFontAsset} from "../../../../../✳️any/🧬️schema/📝️text/🗂️fonts/🟦️.ts";
export interface ImportFontAsset {readonly assetId:string;readonly asset:DrawingFontAsset}
export function importFontAssetDiff(fonts:Readonly<Record<string,DrawingFontAsset>>,{assetId,asset}:ImportFontAsset):{entries:Record<string,DrawingFontAsset>} {
  if(!assetId||assetId.length>4096||Object.hasOwn(fonts,assetId)||!asset.family||asset.family.length>512||!Number.isInteger(asset.weight)||asset.weight<1||asset.weight>1000||!/^[0-9a-f]{64}$/.test(asset.root)||!Number.isInteger(asset.byteSize)||asset.byteSize<1||asset.byteSize>33554432)throw new Error("Invalid or occupied drawing font asset / Ungültige oder belegte Schriftressource");
  return {entries:{[assetId]:{...asset}}};
}
