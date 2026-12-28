/** 🧫️ Pane anchor vectors agree with independent SQL visibility. */
import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json";
import {placePaneOverlay} from "../🟦️.tsx";
test("pane placement keeps valid anchors and hides unavailable points",()=>{const db=new Database(":memory:"),query=db.query("SELECT ?1 IS NOT NULL AND ?2 IS NOT NULL AND ?1 >= 0 AND ?2 >= 0 AS visible");try{for(const row of cases){const values:Record<string,string>={},style={visibility:"",setProperty:(name:string,value:string)=>{values[name]=value;}},element={style} as unknown as HTMLElement;placePaneOverlay(element,row.point);expect(style.visibility).toBe(row.visible?"visible":"hidden");expect(Boolean((query.get(row.point?.x??null,row.point?.y??null) as {visible:number}).visible)).toBe(row.visible);if(row.point&&row.visible){expect(values["--pane-anchor-x"]).toBe(row.point.x+"px");expect(values["--pane-anchor-y"]).toBe(row.point.y+"px");}}}finally{db.close();}});
