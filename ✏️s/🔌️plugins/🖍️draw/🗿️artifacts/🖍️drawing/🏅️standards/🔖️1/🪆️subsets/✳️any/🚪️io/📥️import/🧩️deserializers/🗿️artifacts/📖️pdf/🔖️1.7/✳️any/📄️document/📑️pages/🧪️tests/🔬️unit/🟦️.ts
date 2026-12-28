/** 🧪️ Page ranges, grid, list keys and texts against the shared cases. */
import {describe,expect,test} from "bun:test";
import fixture from "../🧫️fixtures/🔣️.json";
import {choiceKey,formatPages,pageGrid,PdfPageChoice,pageRow,pagesConfirm,pagesLeftOut,pagesSummary,parsePages,PDF_PAGES_REFUSALS,type PdfChoiceOutcome} from "../../🟦️.ts";

describe("PDF page choice",()=>{
  test("typed pages",()=>{
    for(const row of fixture.parse){
      expect<unknown>(parsePages(row.text,row.count)).toEqual(row.pages?{pages:row.pages}:{refusal:row.refusal});
      if(row.refusal)expect(PDF_PAGES_REFUSALS).toHaveProperty([row.refusal]);
    }
    for(const row of fixture.format){
      expect(formatPages(row.pages)).toBe(row.text);
      if(row.pages.length)expect<unknown>(parsePages(row.text,100)).toEqual({pages:row.pages});
    }
  });
  test("grid",()=>{
    for(const row of fixture.grid as any[])expect<unknown>(pageGrid(row.sizes,row.centre)).toEqual(row.corners);
  });
  test("keys",()=>{
    for(const row of fixture.keys as any[]){
      const choice=new PdfPageChoice(row.count);
      let outcome:PdfChoiceOutcome|undefined;
      for(const [name,command] of row.presses){const key=choiceKey(name,command);if(key)outcome=choice.press(key);}
      expect<unknown>([choice.pages(),choice.focus,outcome??null]).toEqual([row.chosen,row.focus,row.outcome]);
    }
  });
  test("texts",()=>{
    for(const row of fixture.texts.summary)expect(pagesSummary(row.count,row.chosen)).toEqual({en:row.en,de:row.de});
    for(const row of fixture.texts.row)expect(pageRow(row.page,row.count,row.chosen,row.size as [number,number])).toEqual({en:row.en,de:row.de});
    for(const row of fixture.texts.confirm)expect(pagesConfirm(row.chosen)).toEqual({en:row.en,de:row.de});
    for(const row of fixture.texts.leftOut)expect(pagesLeftOut(row.name,row.pages)).toEqual({en:row.en,de:row.de});
  });
});
