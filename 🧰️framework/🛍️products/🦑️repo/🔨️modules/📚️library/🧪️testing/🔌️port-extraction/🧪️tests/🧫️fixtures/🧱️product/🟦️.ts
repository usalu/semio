import {join} from "node:path";
import rows from "./🔣️.json" with {type:"json"};
import * as clock from "./🕰️clock.ts";
import {measure} from "./📏️measure.ts";

const prefix="product:";

function label(name:string):string{return prefix+join("a",name);}

/** 🧱️ Fixture product function: real imports, a top-level helper and constant, a global and `import.meta`. */
export function describeV1(name:string):string{
 return [label(name),measure(name),rows.length,clock.now(),import.meta.url.split("/").at(-1),String(Math.max(1,2))].join("|");
}

/** 🧱️ Fixture product arrow constant that uses a port-able import twice. */
export const twiceV1=(name:string):number=>measure(name)+measure(name);

/** 🧱️ Fixture product function with a relative dynamic import. */
export const lateV1=async(name:string):Promise<number>=>(await import("./📏️measure.ts")).measure(name);
