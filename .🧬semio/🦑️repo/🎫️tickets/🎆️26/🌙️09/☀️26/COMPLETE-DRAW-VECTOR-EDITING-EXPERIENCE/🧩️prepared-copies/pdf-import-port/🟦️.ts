/** 🧪️ PDF pages through `importDocument`: page count, page places, hidden layers, text and refusals of the shared cases are cross-checked with PDF.js; the notices with the import's own list. */
import {describe,expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import law from "../🧫️fixtures/🔣️.json";
import {chosenPages,defaultPageSentences,pageGrid,parsePages,PDF_PAGES_CHOSEN,PDF_PAGES_REFUSALS} from "../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/📑️pages/🟦️.ts";
import {pdfNoticeLabel} from "../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/📢️report/🟦️.ts";
import {PdfBatch} from "../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/📚️batch/🟦️.ts";

const layers=new URL("../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/📄️layers.pdf",import.meta.url);
const shapes=new URL("../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/📄️document/🧪️tests/🧫️fixtures/📄️shapes.pdf",import.meta.url);
const bytesOf=(row:any):Uint8Array=>row.source===undefined?new Uint8Array(readFileSync(row.file==="shapes.pdf"?shapes:layers)):new TextEncoder().encode(row.source);
const open=async(row:any)=>(await import("pdfjs-dist/legacy/build/pdf.mjs")).getDocument({data:bytesOf(row),verbosity:0}).promise;

describe("PDF pages through importDocument",()=>{
  for(const row of law.cases as any[]){
    test(row.id,async()=>{
      const batch=new PdfBatch([row.file],undefined,{document:"import",root:"pdf"});
      if(row.refusal){
        await expect(open(row)).rejects.toMatchObject({name:row.refusal});
        batch.fail(row.code);
        expect(batch.take().notice).toEqual(row.notice);
        return;
      }
      const document=await open(row);
      expect(document.numPages).toBe(row.numberOfPages);
      if(row.dialog){
        expect(row.dialog.pageCount).toBe(document.numPages);
        const typed=row.pages===undefined?undefined:parsePages(row.pages,document.numPages);
        expect(row.dialog.pages).toBe(row.pages??(document.numPages<=PDF_PAGES_CHOSEN?"all":`1-${PDF_PAGES_CHOSEN}`));
        expect(typed&&"refusal" in typed?PDF_PAGES_REFUSALS[typed.refusal]:null).toEqual(row.notice);
        return;
      }
      if(row.request){
        expect("refusal" in parsePages(row.pages,row.pageCount)).toEqual(false);
        expect(document.numPages).toBe(row.pageCount);
        return;
      }
      const chosen=chosenPages(row.pages,document.numPages,1);
      if("refusal" in chosen)throw new Error(chosen.refusal);
      const pages=await Promise.all(chosen.pages.map(number=>document.getPage(number)));
      const sizes=pages.map((page):[number,number]=>[page.view[2]!-page.view[0]!,page.view[3]!-page.view[1]!]);
      const drop=law.drop as [number,number];
      const corners=pages.length>1?pageGrid(sizes,drop):sizes.map(([width,height]):[number,number]=>[drop[0]-width/2,drop[1]-height/2]);
      expect(corners).toEqual(row.groups.map((group:any)=>group.at));
      const optional=await document.getOptionalContentConfig();
      const hidden=[...optional].filter(([,group]:any)=>!group.visible).map(([,group]:any)=>group.name);
      if(chosen.pages.includes(1))expect(hidden).toEqual(row.hidden??[]);
      const text=(await Promise.all(pages.map(async page=>(await page.getTextContent()).items.map((item:any)=>item.str)))).flat().filter(Boolean);
      expect(text).toEqual(row.text??[]);
      expect(row.pages===undefined&&document.numPages>1?pdfNoticeLabel(defaultPageSentences(document.numPages)):null).toEqual(row.notice);
    });
  }
});
