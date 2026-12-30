import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { readFileSync } from "node:fs";
import { openDocumentLabel, readLibraryRows, requireLibraryDocument } from "./bim-document-list.ts";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/";
const words=JSON.parse(readFileSync(root+"🧬️schema/🔣️.json","utf8")).definitions.Words.const;
const library=(html:string)=>new JSDOM(`<section data-semio-document-library><ul>${html}</ul></section>`).window.document.querySelector("section")!;
const row=(id:string,label:string,name:string,time:string,current=false)=>`<li data-semio-document-id="${id}"><button data-semio-action="open" aria-label="${label}" aria-current="${current}">${name}</button><span><time datetime="2026-12-29T12:00:00.000Z">${time}</time></span></li>`;

test("current library keeps exact accessible names and changed timestamps in the same row",()=>{
 const source=readFileSync(root+"🟦️.tsx","utf8");
 for(const anchor of ['data-semio-document-id={entry.id}','data-semio-action="open"','aria-label={text("open", { name })}','<time dateTime={new Date(entry.changedAt).toISOString()}>{text("changed"'])expect(source).toContain(anchor);
 for(const locale of ["en","de"] as const){
  expect(openDocumentLabel("Hall",locale)).toBe(words.open[locale].replace("{name}","Hall"));
  const changed=words.changed[locale].replace("{date}","12:00"),label=openDocumentLabel("Hall",locale);
  const rows=readLibraryRows(library(row("id-1",label,"Hall",changed,true)));
  expect(requireLibraryDocument(rows,"Hall",locale)).toMatchObject({id:"id-1",name:"Hall",label,current:true});
 }
});

test("missing, ambiguous or unwitnessed saved rows are refused",()=>{
 const label=openDocumentLabel("Hall","en"),good=row("id-1",label,"Hall","Changed 12:00");
 for(const html of ["",good+row("id-2",label,"Hall","Changed 12:01"),good.replace("Changed 12:00",""),good.replace("2026-12-29T12:00:00.000Z","bad"),good.replace("id-1","")])expect(()=>requireLibraryDocument(readLibraryRows(library(html)),"Hall","en")).toThrow();
});
