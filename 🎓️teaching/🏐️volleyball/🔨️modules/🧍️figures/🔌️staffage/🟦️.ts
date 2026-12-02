/** 🔌️ The one place where the volleyball figures reach into the staffage archive: everything browser-safe is re-exported under neutral names (the disk loader is `./📥️files/🟦️.ts`), so the sampler never names a staffage path and a package import (`@teaching/staffage`) replaces this file alone.
 * @see ../../../../🏛️architecture/🧍️staffage/📦️packages/🟦️typescript/🟦️.ts — the staffage barrel */
export type { Asset, StyleId } from "../../../../🏛️architecture/🧍️staffage/🧬️schema/🟦️.ts";
export type { Styling } from "../../../../🏛️architecture/🧍️staffage/🔨️modules/🔗️contracts/🟦️.ts";
export { modelOf as figureDocumentOf } from "../../../../🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
export { qualityOf as figureQualityOf } from "../../../../🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/⏱️job/🟦️.ts";
export { authoredAt as figureVolumeOf, listOf as figureSolidsOf } from "../../../../🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🧊️solids/🟦️.ts";
export { surfacesOf as figureSurfaceGroupsOf } from "../../../../🏛️architecture/🧍️staffage/🔨️modules/🧊️volume/🟦️.ts";
