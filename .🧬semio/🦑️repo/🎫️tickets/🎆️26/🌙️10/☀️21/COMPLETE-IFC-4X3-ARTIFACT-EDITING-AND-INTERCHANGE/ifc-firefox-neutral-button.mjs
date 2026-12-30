/** 🎹 Checks how the stock Firefox BiDi driver activates a native button on a neutral page. */
import assert from "node:assert/strict";

export async function checkNativeKeyboard(c){
  const {command,context:original}=c;
  const {context}=await command("browsingContext.create",{type:"tab"});
  const evaluate=async expression=>{
    const result=await command("script.evaluate",{expression,target:{context},awaitPromise:true,resultOwnership:"none"});
    assert.equal(result.type,"success");
    return result.result.value;
  };
  try{
    await command("browsingContext.activate",{context});
    await command("browsingContext.navigate",{context,url:"data:text/html,"+encodeURIComponent('<!doctype html><button type="button" id="probe">Activate</button>'),wait:"complete"});
    assert.equal(await evaluate('window.hits=[];let b=document.querySelector("#probe");for(const type of ["click","keydown","keypress","keyup"]){b.addEventListener(type,event=>hits.push([event.type,event.key,event.code,event.isTrusted,event.defaultPrevented]));}b.focus();document.activeElement===b'),true);
    for(const value of ["\uE00D","\uE006","\uE007"]){
      await command("input.performActions",{context,actions:[{type:"key",id:"neutral",actions:[{type:"keyDown",value},{type:"keyUp",value}]}]});
      await command("input.releaseActions",{context});
    }
    const keys=JSON.parse(await evaluate("JSON.stringify(window.hits)"));
    assert.ok(keys.some(([kind])=>kind==="keydown"),"driver did not send any keyboard events");
    return {keys,clicks:keys.filter(([kind])=>kind==="click").length};
  }finally{await command("browsingContext.close",{context});await command("browsingContext.activate",{context:original});}
}
