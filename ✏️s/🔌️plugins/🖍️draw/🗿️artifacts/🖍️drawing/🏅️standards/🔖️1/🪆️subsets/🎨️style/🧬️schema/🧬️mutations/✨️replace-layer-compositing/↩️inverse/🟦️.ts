/** ↩️ Restore a layer's authored compositing facet. */
import type {ReplaceLayerCompositing} from "../🦠️mutation/🟦️.ts";
import type {DrawingCompositing} from "../../../../../✳️any/🧬️schema/✨️compositing/🟦️.ts";
export function inverse(payload:ReplaceLayerCompositing,compositing:DrawingCompositing|undefined):ReplaceLayerCompositing[]{return[compositing===undefined?{layerId:payload.layerId}:{layerId:payload.layerId,compositing}];}
