import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
export const sourceFile=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/viewport-input.ts");
export const preimage="cac0490e34f58dcd581f312087d3a1e76a08bf2697ffafe86b9c64847ebb186a";
export function panTapSource(input:string):string {
 const rep=(a:string,b:string)=>{if(input.split(a).length!==2)throw Error("pan tap anchor: "+a);input=input.replace(a,b);};
 rep('type Drag = Pointer & { pointer: number; origin: Pointer; moved: boolean; pan: boolean };','type Drag = Pointer & { pointer: number; origin: Pointer; moved: boolean; pan: boolean; pickable: boolean };');
 rep('drag = { ...position, pointer: event.pointerId, origin: position, moved: middleButton, pan: middleButton || event.shiftKey || panMode };','drag = { ...position, pointer: event.pointerId, origin: position, moved: middleButton, pan: middleButton || event.shiftKey || panMode, pickable: !middleButton && (event.pointerType === "touch" || (!event.shiftKey && (!panMode || !(event.ctrlKey || event.altKey || event.metaKey)))) };');
 rep('drag = { ...point, pointer: next, origin: point, moved: true, pan: true };','drag = { ...point, pointer: next, origin: point, moved: true, pan: true, pickable: false };');
 rep('if (!drag.pan && !drag.moved && Math.hypot(event.clientX - drag.origin.x, event.clientY - drag.origin.y) <= 4) pick(event.clientX, event.clientY);','if (drag.pickable && !drag.moved && (event.pointerType === "touch" || (!event.shiftKey && (!drag.pan || !(event.ctrlKey || event.altKey || event.metaKey)))) && Math.hypot(event.clientX - drag.origin.x, event.clientY - drag.origin.y) <= 4) pick(event.clientX, event.clientY);');
 return input;
}
export function register(){const before=readFileSync(sourceFile,"utf8");if(createHash("sha256").update(before).digest("hex")!==preimage)throw Error("Pan tap preimage changed");const content=panTapSource(before);plugin({name:"pan-tap",setup(build){build.onLoad({filter:/viewport-input[.]ts$/},args=>args.path===sourceFile?{contents:content,loader:"ts",resolveDir:dirname(sourceFile)}:undefined);}});}
