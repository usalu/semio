import {test,expect} from "bun:test";
import {resolve} from "node:path";
const {readEditionDraftCommands}=await import(resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/draft-replay.ts")),valid={kind:"forkIdentifier",product:246n,relation:351n,set:324n,property:323n,value:"Occurrence reference"};
test("draft admits only bounded fork command envelopes",()=>{expect(readEditionDraftCommands([valid,{kind:"undo"},{kind:"redo"}])).toEqual([valid,{kind:"undo"},{kind:"redo"}]);for(const input of [{...valid,extra:1},{...valid,property:0n},{...valid,set:323n},{...valid,value:String.fromCharCode(0xd800)},{...valid,value:"x".repeat(32768)}])expect(()=>readEditionDraftCommands([input])).toThrow()});
