/** 🕰️ Choosing a font: done, undone, redone and interleaved with another author's edits of the same text; checked against Immer. */
import {expect,test} from "bun:test";
import {produce} from "immer";
import {applyTextFontEdit,type ReplaceTextFont} from "../../🦠️mutation/🟦️.ts";
import {inverse} from "../../↩️inverse/🟦️.ts";
import before from "../../../../../🧪️tests/🧫️fixtures/🧬️mutations/🧵️replace-text-path/🧵️follows/📸️snapshot/⬅️before/🔣️.json";
import law from "./🧫️fixtures/🔣️.json";

type Step={name:string;apply?:Record<string,unknown>&{mutation:string;layerId:string};keep?:string;undo?:string;redo?:string;font:unknown;content:string};
type Layer={id:string;kind:string;content?:string;font?:ReplaceTextFont["font"]};
type Document={layers:readonly Layer[]};

test("a chosen font is done, undone and redone beside another author's edits",()=>{
  let document=before as unknown as Document,expected=document;
  const kept=new Map<string,{edit:ReplaceTextFont;back:ReplaceTextFont}>(),text=(of:Document)=>of.layers.find(layer=>layer.id===law.layerId)!;
  const change=(edit:ReplaceTextFont)=>{
    document=applyTextFontEdit(document,edit);
    expected=produce(expected,draft=>{const layer=draft.layers.find(layer=>layer.id===edit.layerId)!;if(edit.font===undefined)delete layer.font;else layer.font=edit.font;});
  };
  for(const step of law.steps as Step[]){
    if(step.apply?.mutation==="replaceTextFont"){
      const edit=step.apply as unknown as ReplaceTextFont;
      if(step.keep)kept.set(step.keep,{edit,back:inverse(edit,text(document).font)[0]!});
      change(edit);
    }else if(step.apply){
      const{mutation,layerId,...fields}=step.apply,write=(of:Document)=>produce(of,draft=>{Object.assign(draft.layers.find(layer=>layer.id===layerId)!,fields);});
      document=write(document);expected=write(expected);
    }else change(step.undo?kept.get(step.undo)!.back:kept.get(step.redo!)!.edit);
    expect([text(document).font??null,text(document).content],step.name).toEqual([step.font,step.content]);
    expect(document,step.name).toEqual(expected);
  }
  expect(()=>applyTextFontEdit(document,{layerId:"shape-a"})).toThrow();
  expect(()=>applyTextFontEdit(document,{layerId:"gone"})).toThrow();
});
