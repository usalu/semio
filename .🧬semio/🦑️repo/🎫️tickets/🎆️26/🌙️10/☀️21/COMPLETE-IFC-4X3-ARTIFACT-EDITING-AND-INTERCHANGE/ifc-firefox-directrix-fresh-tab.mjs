/** 🎹 Exercises a trusted Space restart in an independently focused stock Firefox tab. */
import assert from "node:assert/strict";
import {resolve} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";

export async function checkFreshDirectrix(c){
  const {command,context:previous}=c;
  const url=await c.evaluate("location.href");
  const {context}=await command("browsingContext.create",{type:"tab"});
  const evaluate=async expression=>{
    const result=await command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});
    assert.equal(result.type,"success",JSON.stringify(result));
    return result.result.value;
  };
  const wait=async expression=>{
    for(let n=0;n<125;n++){if(await evaluate(expression))return;await delay(80);}
    throw Error("Firefox state was not reached: "+expression+" "+await evaluate('document.querySelector("#status").textContent'));
  };
  const input=(name,value)=>evaluate(`(()=>{const e=document.getElementById(${JSON.stringify(name)});e.value=${JSON.stringify(value)};e.dispatchEvent(new Event("input",{bubbles:true}));e.dispatchEvent(new Event("change",{bubbles:true}));})()`);
  const button='document.querySelector("#swept-directrix")';
  try{
    await command("browsingContext.activate",{context});
    await command("browsingContext.setViewport",{context,viewport:{width:1100,height:875}});
    await command("browsingContext.navigate",{context,url,wait:"complete"});
    await input("language","en");
    const {nodes}=await command("browsingContext.locateNodes",{context,locator:{type:"css",value:"#file"}});
    assert.equal(nodes.length,1);
    const file=resolve(root,"🧪️fixtures/official/reinforcing-assembly.ifc");
    await command("input.setFiles",{context,element:{sharedId:nodes[0].sharedId},files:[file]});
    await wait('!document.querySelector("#entity-search").disabled');
    await input("entity-search","248");
    await wait('!!document.querySelector(\'#entity option[value="248"]\')');
    await input("entity","248");
    await wait(button+'&&!'+button+'.disabled&&'+button+'.getAttribute("aria-disabled")!=="true"');
    await evaluate(button+'.click();document.querySelector("#cancel").click()');
    await wait('document.querySelector("#status").textContent.includes("Cancelled")&&'+button+'.getAttribute("aria-disabled")!=="true"');
    await command("browsingContext.activate",{context});
    await evaluate(button+".focus()");
    assert.equal(await evaluate("document.hasFocus()&&document.activeElement==="+button),true);
    await command("input.performActions",{context,actions:[{type:"key",id:"restart-space",actions:[{type:"keyDown",value:"\uE00D"},{type:"keyUp",value:"\uE00D"}]}]});
    await command("input.releaseActions",{context});
    await wait(button+'.getAttribute("aria-pressed")==="true"');
    return {trustedKeyboardRestart:true,entity:248};
  }finally{await command("browsingContext.close",{context});await command("browsingContext.activate",{context:previous});}
}
