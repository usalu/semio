/** 🧪️ Text without outlines stays editable text: wide gaps become spaces and a catalog family is kept. */
import {expect,test} from "bun:test";
import law from "../🧫️fixtures/🔤️kept-text.json";
import {PdfImportJob} from "../../🟦️.ts";

test("kept text joins wide gaps and keeps a catalog family",()=>{
  const job=new PdfImportJob(law.program as any,"kept");
  while(!job.advance(64).done);
  const {document,report}=job.take();
  expect((document.layers as any[]).map(layer=>({content:layer.content,fontFamily:layer.fontFamily}))).toEqual(law.texts);
  expect(report.dropped).toEqual(law.dropped);
});
