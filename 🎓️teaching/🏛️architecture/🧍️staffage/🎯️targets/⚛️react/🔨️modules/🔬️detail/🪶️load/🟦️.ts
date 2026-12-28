/** 🪶️ Warms the viewer and inspectors without importing the passive preview. */
import { ASSET_DETAIL_MODULE_META, recoveredModuleUrl } from "../../⚡️intent-preload/🟦️.ts";

type DetailPage = typeof import("../🟦️.tsx").OpenedAssetPage;
let detailModule: Promise<DetailPage> | undefined;
let loaded: DetailPage | undefined;
let retryDetail = false;

/** 🔭️ The detail page when its module has finished loading. */
export const readAssetDetail = (): DetailPage | undefined => loaded;

/** 🪶️ Prepares the selected viewer while leaving its WebGL context on demand. */
export function warmAssetDetail(): Promise<DetailPage> {
  if (detailModule) return detailModule;
  const retryUrl = recoveredModuleUrl(ASSET_DETAIL_MODULE_META, retryDetail);
  const pending: Promise<typeof import("../🟦️.tsx")> = retryUrl === undefined ? import("../🟦️.tsx") : import(/* @vite-ignore */ retryUrl);
  return detailModule = pending.then(({ OpenedAssetPage }) => {
    loaded = OpenedAssetPage;
    return OpenedAssetPage;
  }, (error: unknown) => {
    detailModule = undefined;
    retryDetail = true;
    throw error;
  });
}
