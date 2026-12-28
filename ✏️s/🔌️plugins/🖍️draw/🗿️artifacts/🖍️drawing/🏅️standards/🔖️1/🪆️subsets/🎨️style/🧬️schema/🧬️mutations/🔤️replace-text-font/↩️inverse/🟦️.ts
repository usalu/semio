/** ↩️ Restore the carried font a text asked for before. */
import type {ReplaceTextFont} from "../🦠️mutation/🟦️.ts";
import type {DrawingTextFont} from "../../../../../✳️any/🧬️schema/📝️text/🗂️fonts/🟦️.ts";
export function inverse(payload:ReplaceTextFont,font:DrawingTextFont|undefined):ReplaceTextFont[]{return[font===undefined?{layerId:payload.layerId}:{layerId:payload.layerId,font}];}
