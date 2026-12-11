import {test,expect} from "bun:test";
import {DOMParser} from "@xmldom/xmldom";
import {SVGLoader} from "three/addons/loaders/SVGLoader.js";
import fixture from "../🧫️fixtures/🔤️scanner.json" with {type:"json"};
import {EditableSvgTextPathCursor,parseEditableSvgPath} from "../../🟦️.ts";

test("path scanner budgets whitespace and a single long numeric token",()=>{
 const source=`M${" ".repeat(fixture.padding)}${"0".repeat(fixture.digits)} 0 L${fixture.end.join(" ")}`,job=new EditableSvgTextPathCursor(source);for(let n=0;n<100;n++)expect(job.advance(8)).toBe(false);expect(()=>job.finish()).toThrow();let turns=100;while(!job.advance(8))turns++;expect(turns).toBeGreaterThan((fixture.padding+fixture.digits)/8);const result=job.finish();expect(result).toEqual([{kind:"move",to:[0,0]},{kind:"line",to:fixture.end}]);
 const cancelled=new EditableSvgTextPathCursor(source);expect(cancelled.advance(fixture.padding+5)).toBe(false);cancelled.cancel();expect(()=>cancelled.finish()).toThrow();expect(()=>cancelled.advance(1)).toThrow();
 const prior=Reflect.get(globalThis,"DOMParser");Reflect.set(globalThis,"DOMParser",DOMParser);try{const points=new SVGLoader().parse(`<svg xmlns="http://www.w3.org/2000/svg"><path d="${source}"/></svg>`).paths[0]!.subPaths[0]!.getPoints();expect(points.at(-1)!.toArray()).toEqual(fixture.end);}finally{if(prior===undefined)Reflect.deleteProperty(globalThis,"DOMParser");else Reflect.set(globalThis,"DOMParser",prior);}
});

test("numeric and compact arc grammar stays exact across small budgets",()=>{for(const source of fixture.valid){const expected=parseEditableSvgPath(source);for(const budget of [1,3,11]){const job=new EditableSvgTextPathCursor(source);while(!job.advance(budget)){}expect(job.finish()).toEqual(expected);}}for(const row of fixture.invalid){const job=new EditableSvgTextPathCursor(row.source);expect(()=>{while(!job.advance(1)){};job.finish();}).toThrow(row.error);}});
