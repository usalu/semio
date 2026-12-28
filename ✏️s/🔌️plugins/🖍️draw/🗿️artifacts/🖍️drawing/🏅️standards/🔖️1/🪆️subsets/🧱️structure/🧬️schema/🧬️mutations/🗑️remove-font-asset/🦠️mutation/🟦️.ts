/** 🗑️ Font asset removal; texts keep the family they name. */
import type {DrawingFontAsset} from "../../../../../✳️any/🧬️schema/📝️text/🗂️fonts/🟦️.ts";
export interface RemoveFontAsset {readonly assetId:string}
export function removeFontAssetDiff(fonts:Readonly<Record<string,DrawingFontAsset>>,{assetId}:RemoveFontAsset):{entries:Record<string,null>} {
  if(!Object.hasOwn(fonts,assetId))throw new Error("Font asset no longer exists / Die Schriftressource besteht nicht mehr");
  return {entries:{[assetId]:null}};
}
