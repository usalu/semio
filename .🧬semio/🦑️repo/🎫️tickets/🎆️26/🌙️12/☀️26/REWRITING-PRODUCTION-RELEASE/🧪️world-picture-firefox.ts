import assert from "node:assert/strict";
import { constants } from "node:fs";
import { cp, mkdir, readdir, rm } from "node:fs/promises";
import { join } from "node:path";
import { PNG } from "pngjs";

/** 🦊️ Tests the live synthetic World in stock Firefox through its supported BiDi endpoint. */
export async function firefoxWorldPictureProof(address: string, scratch: string) {
  const installed = "/Applications/Firefox.app";
  const isolated = join(scratch, "F.app");
  for (const entry of await readdir(installed, { recursive:true })) assert.ok(join(isolated,entry).length <= 256, "Firefox bundle exceeds the path limit");
  await cp(installed, isolated, { recursive:true, verbatimSymlinks:true, mode:constants.COPYFILE_FICLONE });
  const profile = join(scratch,"profile");
  await mkdir(profile);
  const browser = Bun.spawn([join(isolated,"Contents","MacOS","firefox"),"--no-remote","--profile",profile,"--remote-debugging-port=0","about:blank"], {stdin:"ignore",stdout:"pipe",stderr:"pipe"});
  let socket: WebSocket | undefined;
  try {
    const endpoint = Promise.withResolvers<string>();
    const tails: string[] = [];
    async function observe(stream: ReadableStream<Uint8Array>, index: number) {
      const reader = stream.getReader(), decode = new TextDecoder();
      tails[index] = "";
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        tails[index] = (tails[index] + decode.decode(value,{stream:true})).slice(-3000);
        const match = tails[index].match(/WebDriver BiDi listening on (ws:\/\/(?:127\.0\.0\.1|localhost|\[::1\]):\d+)/iu);
        if (match) endpoint.resolve(match[1]!);
      }
    }
    void Promise.all([observe(browser.stdout,0),observe(browser.stderr,1)]).then(() => endpoint.reject(new Error("Firefox exited before BiDi: "+tails.join("\n"))),endpoint.reject);
    const timer = setTimeout(() => endpoint.reject(new Error("Firefox BiDi unavailable: "+tails.join("\n"))),25000);
    let url: string;
    try { url = await endpoint.promise; } finally { clearTimeout(timer); }
    socket = new WebSocket(url + "/session");
    const ws = socket;
    await new Promise<void>((ready,fail) => { ws.addEventListener("open",()=>ready(),{once:true}); ws.addEventListener("error",()=>fail(new Error("Firefox BiDi connection failed")),{once:true}); });
    let next = 0;
    const messages: string[] = [];
    ws.addEventListener("message", event => { const r = JSON.parse(String(event.data)); if(r.method === "log.entryAdded" && r.params.level === "error") messages.push(String(r.params.text).slice(0,512)); });
    async function send(method: string, params: Record<string,unknown> = {}) {
      const id = ++next;
      return await new Promise<any>((ready,fail) => {
        const timeout = setTimeout(()=>{ws.removeEventListener("message",receive);fail(new Error("BiDi timeout: "+method));},20000);
        function receive(event: MessageEvent) { const result=JSON.parse(String(event.data)); if(result.id!==id)return; clearTimeout(timeout);ws.removeEventListener("message",receive);if(result.type==="error")fail(new Error(method+": "+result.error+" "+result.message));else ready(result.result); }
        ws.addEventListener("message",receive); ws.send(JSON.stringify({id,method,params}));
      });
    }
    const session = await send("session.new",{capabilities:{alwaysMatch:{browserName:"firefox"}}});
    await send("session.subscribe",{events:["log.entryAdded"]});
    const {context} = await send("browsingContext.create",{type:"tab"});
    await send("browsingContext.setViewport",{context,viewport:{width:800,height:700},devicePixelRatio:1});
    await send("browsingContext.navigate",{context,url:address,wait:"interactive"});
    async function evaluate(expression: string): Promise<any> {
      const result = await send("script.evaluate",{expression,target:{context},awaitPromise:false});
      if(result.type!=="success") throw new Error(JSON.stringify(result.exceptionDetails));
      return result.result.value;
    }
    async function wait(expression: string, label: string) {
      const deadline=performance.now()+30000;
      while(performance.now()<deadline) { if(await evaluate(expression)) return; await Bun.sleep(100); }
      const state=await evaluate('JSON.stringify({body:document.body.innerText,webgl:!!document.createElement("canvas").getContext("webgl2"),canvases:document.querySelectorAll("canvas").length})');
      throw new Error(label+": "+state+" "+messages.join("\n"));
    }
    await wait('!!document.querySelector(".semio-world-3d-host canvas")',"World canvas unavailable");
    for (const [id,transparent] of [["opaque",false],["transparent",true]] as const) {
      await evaluate('document.getElementById('+JSON.stringify(id)+').click();true');
      await wait('window.__pictureResults.length > '+(id==="opaque"?0:1),"PNG capture unavailable");
      const data = await evaluate('window.__pictureResults['+(id==="opaque"?0:1)+'].data');
      const png = PNG.sync.read(Buffer.from(data.split(",")[1],"base64"));
      assert.equal(png.width,transparent?128:640);assert.equal(png.height,transparent?96:480);
      const alpha=new Set<number>(),colors=new Set<string>();
      for(let i=0;i<png.data.length;i+=4){alpha.add(png.data[i+3]!);colors.add(png.data[i]+","+png.data[i+1]+","+png.data[i+2]+","+png.data[i+3]);}
      assert.ok(colors.size>1);
      if(transparent){assert.ok(alpha.has(0));assert.ok([...alpha].some(v=>v>0));}
      else {
        assert.deepEqual([...alpha],[255]);
        const rect=JSON.parse(await evaluate('JSON.stringify(document.querySelector(".semio-world-3d-host canvas").getBoundingClientRect().toJSON())'));
        const shot=PNG.sync.read(Buffer.from((await send("browsingContext.captureScreenshot",{context,origin:"viewport"})).data,"base64"));
        for(const [x,y] of [[100,100],[320,240],[540,380]]) {
          const a=(y!*png.width+x!)*4,b=((Math.floor(rect.y)+y!)*shot.width+Math.floor(rect.x)+x!)*4;
          const picture=[...png.data.subarray(a,a+3)], screen=[...shot.data.subarray(b,b+3)];
          console.log("firefox view sample",JSON.stringify({rect,shot:[shot.width,shot.height],x,y,picture,screen}));
          for(let c=0;c<3;c++) assert.ok(Math.abs(picture[c]!-screen[c]!)<=2,"PNG differs from Firefox view");
        }
      }
      console.log(JSON.stringify({fixture:"synthetic World3dHost",browser:"firefox",version:session.capabilities.browserVersion,id,width:png.width,height:png.height,alphaValues:alpha.size,colors:colors.size}));
    }
    assert.deepEqual(messages,[]);
    await send("session.end");
  } finally {
    socket?.close();
    browser.kill();
    const timer=setTimeout(()=>browser.kill("SIGKILL"),5000);
    try { await browser.exited; } finally { clearTimeout(timer); }
    await rm(isolated,{recursive:true,force:true,maxRetries:3,retryDelay:100});
  }
}
