/** 🗣️ Retains the decimal separator of an entered earlier-edition property draft. */
import assert from "node:assert/strict";

function replace(source: string, before: string, after: string) {
  assert.equal(source.split(before).length,2,before);
  return source.replace(before,after);
}

export function localDecimalPanel(source: string): string {
  let updated=replace(source,'selected="",draft="",page=0','selected="",draft="",draftLanguage:Language|undefined,page=0');
  updated=replace(updated,'selected="";draft="";page=0','selected="";draft="";draftLanguage=undefined;page=0');
  updated=replace(updated,'oldSerial=serial,oldDraft=draft,oldBad','oldSerial=serial,oldDraft=draft,oldDraftLanguage=draftLanguage,oldBad');
  updated=replace(updated,'draft===oldDraft&&number.validity','draft===oldDraft&&draftLanguage===oldDraftLanguage&&number.validity');
  updated=replace(updated,'parseScalarDraft(kind,draft):null','parseScalarDraft(kind,draft,draftLanguage):null');
  updated=replace(updated,'const numberInput=()=>{if(owner){draft=number.value;onDraftChange();}};','const numberInput=()=>{if(owner){draft=number.value;draftLanguage=language;onDraftChange();}};');
  return replace(updated,'selected,revision,draft] as const','selected,revision,draft,draftLanguage] as const');
}

export function localDecimalScalar(source: string): string {
  return replace(source,'parseScalarDraft(type:string,input:string):EarlierScalarValue|null {',`parseScalarDraft(type:string,input:string,language?:"en"|"de"):EarlierScalarValue|null {
 if(language==="de"&&typeof input==="string"&&(type==="IFCCOUNTMEASURE"||type==="IFCPOSITIVELENGTHMEASURE"||type==="IFCREAL")&&/^[+-]?[0-9]+,[0-9]*(?:[eE][+-]?[0-9]+)?$/u.test(input))input=input.replace(",",".");
`);
}
