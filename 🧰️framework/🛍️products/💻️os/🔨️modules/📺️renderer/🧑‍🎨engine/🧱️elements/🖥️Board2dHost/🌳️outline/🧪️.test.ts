import { expect, test } from "bun:test";
import fixture from "./🔣️.json";
import schema from "./🔣️schema.json";
import Ajv2020 from "ajv/dist/2020.js";
import { BOARD_OUTLINE_PAGE_SIZE, boardOutlineDuplicateIds, boardOutlineRows, boardOutlineSelection, searchBoardOutlineRows } from "./🟦️.ts";
import type { BoardOutlineRow } from "../🔬️board-parsing/🟦️.ts";

test("the neutral fixture conforms to the outline schema", () => { expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true); });
const rows = fixture.rows as BoardOutlineRow[];
const normalize = (text: string, locale: string) => (locale ? text.toLocaleLowerCase(locale) : text.toLowerCase()).normalize("NFD").replace(/\p{M}/gu, "");
test("filters domains and handles duplicate labels", () => {
 expect(boardOutlineRows(rows,{nodes:true,edges:false,handles:true}).map(row=>row.id)).toEqual(["n","h"]);
 expect([...boardOutlineDuplicateIds(rows)].sort()).toEqual(["e","n"]);
});
test("replaces or toggles a unique selection without altering its source", () => {
 const source=["n","e"];
 expect(boardOutlineSelection(source,"h","replace")).toEqual(["h"]);
 expect(boardOutlineSelection(source,"e","invertive")).toEqual(["n"]);
 expect(boardOutlineSelection(source,"h","invertive")).toEqual(["n","e","h"]);
 expect(source).toEqual(["n","e"]);
});
test("search wraps, respects page location and cancellation", async () => {
 const many=Array.from({length:BOARD_OUTLINE_PAGE_SIZE+2},(_,i)=>({id:String(i),granularity:"node" as const,label:i===BOARD_OUTLINE_PAGE_SIZE+1?"Älpha":"other"}));
 expect(await searchBoardOutlineRows(many,"alpha",0,"en",new AbortController().signal,normalize)).toEqual({id:String(BOARD_OUTLINE_PAGE_SIZE+1),offset:BOARD_OUTLINE_PAGE_SIZE});
 expect(await searchBoardOutlineRows(rows,"alpha",2,"en",new AbortController().signal,normalize)).toEqual({id:"n",offset:0});
 const control=new AbortController();control.abort();
 expect(await searchBoardOutlineRows(rows,"alpha",0,"en",control.signal,normalize)).toBeNull();
});

test("search yields and stops when its owner aborts", async () => {
 const control=new AbortController();let turns=0;
 const result=await searchBoardOutlineRows(rows,"missing",0,"en",control.signal,normalize,1,async()=>{turns++;control.abort();});
 expect(result).toBeNull();expect(turns).toBe(1);
});
