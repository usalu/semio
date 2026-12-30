import {test,expect} from "bun:test";
import {plugin} from "bun";
import {resolve} from "node:path";
import {plugin as overlay} from "./ifc-earlier-property-mutation-compose.ts";
plugin(overlay);
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype"),{readEditionDraftCommands}=await import(resolve(base,"draft-replay.ts"));
const name={kind:"set",id:30n,value:"Name"},property={kind:"setPrivateLabel",product:30n,set:9002n,relation:9003n,property:9001n,value:"Changed"};
test("mixed name and private label draft preserves exact acknowledged command order",()=>{const input=[name,property,{kind:"undo"},{kind:"redo"}];expect(readEditionDraftCommands(structuredClone(input))).toEqual(input);});
test("unknown property drafts refuse malformed, ambiguous and accessor fields",()=>{let invoked=false;const getter={...property,get value(){invoked=true;return "unsafe";}};const extraSymbol={...property,[Symbol("extra")]:1};for(const bad of [{...property,product:"30"},{...property,product:0n},{...property,property:18446744073709551616n},{...property,property:9002n},{...property,value:"\ud800"},{...property,value:null},{...property,extra:true},getter,extraSymbol,Object.assign(Object.create({}),property)])expect(()=>readEditionDraftCommands([bad])).toThrow("Invalid IFC local draft command");expect(invoked).toBe(false);});
