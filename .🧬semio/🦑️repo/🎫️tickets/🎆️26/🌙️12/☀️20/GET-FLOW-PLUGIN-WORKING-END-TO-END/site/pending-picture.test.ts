import {expect,it,vi,afterEach} from "vitest";
import cases from "./pending-picture-cases.json";
vi.mock("../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx",()=>({currentShellLocaleV1:()=>"en"}));
import {showPendingImportV1} from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🫥️pending-picture/🟦️.tsx";
afterEach(()=>document.body.replaceChildren());
for(const row of cases)it(row.id,()=>{
 const shell=document.createElement("main"),window=document.createElement("section"),body=document.createElement("div");
 window.dataset.slot="window";window.id="picture-window";body.dataset.slot="window-body";window.append(body);shell.append(window);document.body.append(shell);
 let active=true;const cancel=vi.fn();
 const control=showPendingImportV1({shell:{current:shell},owner:{plugin:"p",app:"a",instance:3,window:"picture-window"},name:"cat.png",preview:"data:image/png;base64,AA==",current:()=>active,cancel});
 expect(body.querySelector("img")?.alt).toBe("cat.png");
 if(row.action==="sent")control.sent(row.share);
 if(row.action==="cancel")body.querySelector("button")!.click();
 if(row.action==="drop")control.drop();
 if(row.action==="stale"){active=false;control.sent(0.5)}
 expect(Boolean(body.querySelector('[data-slot="pending-picture"]'))).toBe(row.visible);
 expect(cancel).toHaveBeenCalledTimes(row.cancelled);
 if(row.action==="sent")expect(body.querySelector("progress")!.value).toBe(row.share);
 control.drop();control.drop();
});
it("does not attach to a different window",()=>{const shell=document.createElement("main");shell.innerHTML='<section data-slot="window" id="other"><div data-slot="window-body"></div></section>';document.body.append(shell);const cancel=vi.fn();const x=showPendingImportV1({shell:{current:shell},owner:{plugin:"p",app:"a",instance:3,window:"missing"},name:"x",preview:"data:image/png;base64,AA==",current:()=>true,cancel});expect(shell.querySelector('[data-slot="pending-picture"]')).toBeNull();x.drop();expect(cancel).not.toHaveBeenCalled()});
