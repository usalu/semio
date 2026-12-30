import {test,expect} from "bun:test";
import { EventEmitter } from "node:events";
import { observePrivacy } from "./privacy-network-observer.ts";

class FakeCDP extends EventEmitter {
  commands:string[]=[];
  async send(method:string,params:any={}) {
    this.commands.push(method);
    if(method==="Target.sendMessageToTarget") {
      const request=JSON.parse(params.message);
      queueMicrotask(()=>this.emit("Target.receivedMessageFromTarget",{sessionId:params.sessionId,message:JSON.stringify({id:request.id,result:{}})}));
    }
    return {};
  }
  async detach() {}
  workerEvent(method:string,params:unknown) {
    this.emit("Target.receivedMessageFromTarget",{sessionId:"worker-1",message:JSON.stringify({method,params})});
  }
}

test("actual observer counts page and worker without retaining sensitive URL or body",async()=>{
  const lane=new FakeCDP();
  const context={newCDPSession:async()=>lane} as never;
  const finish=await observePrivacy(context,{} as never,"http://127.0.0.1:8123/");
  lane.emit("Network.requestWillBeSent",{request:{url:"http://127.0.0.1:8123/index?secret=one",method:"GET",postData:"secret"}});
  lane.emit("Target.attachedToTarget",{sessionId:"worker-1",targetInfo:{type:"worker"}});
  await new Promise(resolve=>setTimeout(resolve,0));
  lane.workerEvent("Network.requestWillBeSent",{request:{url:"https://privacy.invalid/upload?secret=two",method:"POST",postData:"private"}});
  lane.workerEvent("Network.webSocketCreated",{url:"ws://127.0.0.1:8123/?secret=three"});
  const result=await finish();
  expect(result.counts["page:site:safe"]).toBe(1);
  expect(result.counts["worker:external:unsafe"]).toBe(1);
  expect(result.counts["worker:site:unsafe"]).toBe(1);
  expect(result.disallowed).toBe(2);
  expect(result.workers).toBe(1);
  expect(result.observationErrors).toBe(0);
  expect(JSON.stringify(result)).not.toContain("secret");
  expect(JSON.stringify(result)).not.toContain("privacy.invalid");
  expect(JSON.stringify(result)).not.toContain("private");
});
