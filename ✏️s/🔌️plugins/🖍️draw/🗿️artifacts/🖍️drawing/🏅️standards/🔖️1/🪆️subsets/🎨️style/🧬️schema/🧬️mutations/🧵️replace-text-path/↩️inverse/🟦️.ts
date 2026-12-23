/** ↩️ Restore a text layer's authored path binding. */
import type {ReplaceTextPath} from "../🦠️mutation/🟦️.ts";
import type {DrawingTextPath} from "../../../../../✳️any/🧬️schema/📝️text/🧵️path/🟦️.ts";
export function inverse(payload:ReplaceTextPath,path:DrawingTextPath|undefined):ReplaceTextPath[]{return[path===undefined?{layerId:payload.layerId}:{layerId:payload.layerId,path}];}
