import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./request.json" with {type:"json"};
import {preparedWgpuCargoSelectionV1,preparedWgpuRequestSelectionV1} from "../🟦️.ts";

test("only WGPU requests select the authored renderer package",()=>{
 const db=new Database(":memory:"),oracle=db.query("select ? = 'wgpu' as selected");
 for(const row of fixture.cases){const selection=preparedWgpuRequestSelectionV1(row as never),expected=Boolean((oracle.get(row.renderer) as {selected:number}).selected);expect(expected).toBe(row.selected);expect(selection!==undefined).toBe(expected);if(selection){expect(selection).toEqual(preparedWgpuCargoSelectionV1());expect(Object.isFrozen(selection)).toBe(true);expect(Object.isFrozen(selection.packages)).toBe(true);}}
 db.close();
});
