/** 📦 Places exact authored solid coordinates after thousands of unrelated valid STEP records. */
import assert from "node:assert/strict";
import {makeDistinctSolidFixture} from "./ifc-distinct-solid-fixture.ts";

export async function makeLargerSolidSourceFixture(){
 const source=await makeDistinctSolidFixture();
 const marker="\nDATA;\n";
 assert.equal(source.split(marker).length,2);
 const points=Array.from({length:6200},(_,i)=>"#"+(30_000+i)+"=IFCCARTESIANPOINT(("+i+".123456789,1000.,2000.));");
 return source.replace(marker,marker+points.join("\n")+"\n");
}
