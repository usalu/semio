import {test,expect} from "bun:test";
import {openCommandRow,openCommandForm} from "./🎛️commands.mjs";

test("zero-argument row is returned without execution while staged forms open once",async()=>{
 const events:string[]=[],request={prefix:"app.draw.",category:"transfer",command:"importSvg",panelLabel:{en:"Command",de:"Befehl"}};
 const locator=(id:string)=>({first(){return this;},async isVisible(){return id==="command.category.transfer";},async getAttribute(){return "true";},async click(){events.push(id);},async waitFor(){events.push(`visible:${id}`);}});
 const page={locator(selector:string){const match=selector.match(/^\[id="(.*)"\]$/);if(!match)throw Error(selector);return locator(match[1]!);},getByRole(){throw Error("category already visible");}};
 const row=await openCommandRow(page,request);expect(events).toEqual([]);await row.click();expect(events).toEqual(["command.app.draw.importSvg"]);
 events.length=0;await openCommandForm(page,{...request,command:"exportDocument"});expect(events).toEqual(["command.app.draw.exportDocument","visible:command-app.draw.exportDocument-execute"]);
});
