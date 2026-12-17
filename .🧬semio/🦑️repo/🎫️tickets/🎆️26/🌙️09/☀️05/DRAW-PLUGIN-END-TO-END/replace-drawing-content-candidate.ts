import {DrawingAssetsOwner as OriginalIndexedRecord,type DrawingArtifact,type DrawingLayerNode,type DrawingImageAsset,type DrawingArtboard} from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🟦️.ts";
import type {DrawingDiff} from "../../../../../../../✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🟦️.ts";
/** 🖼️ Semantic content change that leaves the document identity and schema in place. */
export type ReplaceDrawingContent = { readonly mutation:"replaceDrawingContent"; readonly title:string|null; readonly layers:DrawingLayerNode[]; readonly assets:DrawingArtifact["assets"]; readonly artboard:DrawingArtboard|null };
/** 🔺️ Cold semantic oracle only; production needs funded incremental diff and inverse owners. */
export function replaceDrawingContentCold(before:DrawingArtifact,after:DrawingArtifact):{readonly mutation:ReplaceDrawingContent;readonly inverse:ReplaceDrawingContent;readonly diff:DrawingDiff}{
 if(before.id!==after.id||before.schema!==after.schema)throw Error("drawing.replacement.identity");
 const content=(doc:DrawingArtifact):ReplaceDrawingContent=>({mutation:"replaceDrawingContent",title:doc.title??null,layers:doc.layers,assets:doc.assets,artboard:doc.artboard??null});
 const entries:Record<string,DrawingImageAsset|null>=Object.create(null);
 for(const [key] of OriginalIndexedRecord.entries(before.assets))entries[key]=null;
 for(const [key,asset] of OriginalIndexedRecord.entries(after.assets))entries[key]=asset;
 return {mutation:content(after),inverse:content(before),diff:{title:after.title??null,artboard:after.artboard??null,assets:{entries},layers:{removed:before.layers.map((layer,index)=>({id:layer.id,index})),inserted:after.layers.map((layer,index)=>({index,layer})),moved:[],modified:[]}}};
}
