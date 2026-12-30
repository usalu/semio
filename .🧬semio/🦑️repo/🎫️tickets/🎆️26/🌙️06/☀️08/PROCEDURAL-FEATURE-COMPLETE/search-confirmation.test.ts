import { describe, it, expect } from "vitest";
import {createElement} from "react";
import {render,fireEvent,cleanup} from "@testing-library/react";
import {searchConfirmedRow,filterSearchPossibles,Search} from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🧪️tests/🧩️component/confirmation.json";
describe("shared search confirmation",()=>{
 for(const c of fixture.filters) it("filters "+c.draft,()=>expect(filterSearchPossibles(c.draft,fixture.rows).map(r=>r.id)).toEqual(c.order.map(i=>fixture.rows[i].id)));
 for(const c of fixture.cases) it("confirms "+JSON.stringify(c),()=>{const rows=c.order.map(i=>fixture.rows[i]);const chosen=c.query===c.draft?rows.findIndex(r=>r.id===c.choice):-1;const active=Math.max(0,chosen);expect(active).toBe(c.active);expect(searchConfirmedRow(c.draft,rows,active,chosen>=0)?.id??null).toBe(c.enter);expect(searchConfirmedRow(c.draft,rows,active,chosen>=0,c.open?"confirm":"closed-space")?.id??null).toBe(c.space)});
 it("keeps spaces in a command and selects it on Enter",()=>{const selected:string[]=[];const rows=fixture.rows.slice(2,4).map(row=>({...row,onSelect:()=>selected.push(row.id)}));const view=render(createElement(Search,{active:true,input:{id:"search"},possibles:rows}));const field=view.container.querySelector("input")!;fireEvent.change(field,{target:{value:"Line"}});expect(fireEvent.keyDown(field,{key:" "})).toBe(true);expect(selected).toEqual([]);fireEvent.keyDown(field,{key:"Enter"});expect(selected).toEqual(["command.line"]);cleanup()});
});
