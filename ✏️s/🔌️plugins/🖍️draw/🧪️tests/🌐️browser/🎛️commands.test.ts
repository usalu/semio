import {test,expect} from "bun:test";
import {openCommandRow,openCommandForm} from "./🎛️commands.mjs";
import fixture from "./🔣️.json";

test("zero-argument row is returned without execution while staged forms open once",async()=>{
 const events:string[]=[],request={...fixture.exportCommand,category:"transfer",command:"importDocument"},{prefix}=request;
 const locator=(id:string)=>({first(){return this;},async isVisible(){return id==="command.category.transfer";},async getAttribute(){return "true";},async click(){events.push(id);},async waitFor(){events.push(`visible:${id}`);}});
 const page={locator(selector:string){const match=selector.match(/^\[id="(.*)"\]$/);if(!match)throw Error(selector);return locator(match[1]!);},getByRole(){throw Error("category already visible");}};
 const row=await openCommandRow(page,request);expect(events).toEqual([]);await row.click();expect(events).toEqual([`command.${prefix}importDocument`]);
 events.length=0;await openCommandForm(page,{...request,command:fixture.exportCommand.command});expect(events).toEqual([`command.${prefix}exportDocument`,`visible:command-${prefix}exportDocument-execute`]);
});
