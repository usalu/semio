import {test,expect} from "bun:test";
import {JSDOM} from "jsdom";
import cases from "./🔣️.json";
import {htmlClipboardItemTextV1,htmlClipboardTableTextV1} from "../🟦️.ts";

test("HTML table clipboard matches neutral cases through a DOM implementation",async()=>{
 const document=new JSDOM("").window.document;
 for(const row of cases)expect(htmlClipboardTableTextV1(row.html,document)??null).toBe(row.text);
 const item={types:["text/html"],getType:async()=>new Blob([cases[0]!.html],{type:"text/html"})};
 expect(await htmlClipboardItemTextV1({read:async()=>[item as ClipboardItem]},document)).toBe(cases[0]!.text);
 expect(await htmlClipboardItemTextV1({read:async()=>{throw Error("denied");}},document)).toBeUndefined();
});
