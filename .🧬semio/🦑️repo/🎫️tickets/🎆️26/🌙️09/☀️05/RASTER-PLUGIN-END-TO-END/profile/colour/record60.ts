import {writeFileSync} from "node:fs";
const [port,url,w,h,type,settle,seconds,out,mode="import",before="25"]=process.argv.slice(2);
const v=await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const ws=new WebSocket(v.webSocketDebuggerUrl);await new Promise(r=>ws.onopen=r);
let id=0;const wait=new Map<number,any>();const targets:any[]=[];const logs:string[]=[];
const send=(method:string,params:any={},sessionId?:string)=>new Promise<any>((ok,no)=>{const n=++id;wait.set(n,[ok,no]);ws.send(JSON.stringify({id:n,method,params,sessionId}))});
ws.onmessage=e=>{const m=JSON.parse(e.data as string);if(m.id){const p=wait.get(m.id);wait.delete(m.id);m.error?p[1](new Error(JSON.stringify(m.error))):p[0](m.result);return}
 if(m.method==="Target.attachedToTarget"){const s=m.params;targets.push({session:s.sessionId,type:s.targetInfo.type,url:s.targetInfo.url});send("Target.setAutoAttach",{autoAttach:true,waitForDebuggerOnStart:false,flatten:true},s.sessionId).catch(()=>{});send("Runtime.enable",{},s.sessionId).catch(()=>{})}
 if(m.method==="Runtime.consoleAPICalled"&&["error","warning"].includes(m.params.type))logs.push(m.params.args.map((a:any)=>a.value??a.description).join(" ").slice(0,200));};
const sleep=(s:number)=>new Promise(r=>setTimeout(r,s*1000));
const {targetId}=await send("Target.createTarget",{url:"about:blank"});
const {sessionId:page}=await send("Target.attachToTarget",{targetId,flatten:true});
await send("Page.enable",{},page);await send("Runtime.enable",{},page);
await send("Target.setAutoAttach",{autoAttach:true,waitForDebuggerOnStart:false,flatten:true},page);
await send("Emulation.setDeviceMetricsOverride",{width:1024,height:768,deviceScaleFactor:1,mobile:false},page);
await send("Page.navigate",{url},page);await sleep(Number(settle));
const ev=async(x:string)=>{const r=await send("Runtime.evaluate",{expression:x,awaitPromise:true,returnByValue:true},page);return r.exceptionDetails?JSON.stringify(r.exceptionDetails).slice(0,300):r.result.value};
const click=async(x:number,y:number)=>{await send("Input.dispatchMouseEvent",{type:"mouseMoved",x,y},page);for(const type of["mousePressed","mouseReleased"])await send("Input.dispatchMouseEvent",{type,x,y,button:"left",clickCount:1},page)};
const shot=async(n:string)=>{const r=await send("Page.captureScreenshot",{format:"jpeg",quality:60},page);writeFileSync(`${out}-${n}.jpg`,Buffer.from(r.data,"base64"))};
await shot("start");
await ev(`window.__inputs=[];{const oc=HTMLInputElement.prototype.click;HTMLInputElement.prototype.click=function(){if(this.type==='file'){window.__inputs.push(this);return}return oc.call(this)};window.showOpenFilePicker=undefined}`);
const stock=()=>ev(`JSON.stringify({busy:(document.body.innerText.match(/Completed units: \\d+/)||[''])[0],load:(document.body.innerText.match(/Loading document[^\\n]*/)||[''])[0],dead:/Plugin Recovery/.test(document.body.innerText)})`);
const drag=async(x0:number,y0:number,x1:number,y1:number)=>{await send("Input.dispatchMouseEvent",{type:"mouseMoved",x:x0,y:y0},page);await send("Input.dispatchMouseEvent",{type:"mousePressed",x:x0,y:y0,button:"left",buttons:1,clickCount:1},page);for(let i=1;i<=24;i++){await send("Input.dispatchMouseEvent",{type:"mouseMoved",x:x0+(x1-x0)*i/24,y:y0+(y1-y0)*i/24,button:"left",buttons:1},page);await sleep(0.012)}await send("Input.dispatchMouseEvent",{type:"mouseReleased",x:x1,y:y1,button:"left",clickCount:1},page)};
const importImage=async()=>{await click(13,14);await sleep(1);await click(80,89);await sleep(2);
console.log("import",await ev(`(async()=>{const w=${w},h=${h},c=new OffscreenCanvas(w,h),g=c.getContext('2d'),d=g.createImageData(w,h),a=d.data;for(let y=0,i=0;y<h;y++)for(let x=0;x<w;x++,i+=4){a[i]=(x/w*255)|0;a[i+1]=(y/h*255)|0;a[i+2]=(128+100*Math.sin(x/60)*Math.cos(y/45))|0;a[i+3]=255}g.putImageData(d,0,0);const b=await c.convertToBlob({type:'${type}',quality:0.9});const f=new File([b],'gen.${type==="image/png"?"png":"jpg"}',{type:'${type}'});const inp=[...window.__inputs,...document.querySelectorAll('input[type=file]')].pop();if(!inp)return 'no input';const t=new DataTransfer();t.items.add(f);inp.files=t.files;inp.dispatchEvent(new Event('input',{bubbles:true}));inp.dispatchEvent(new Event('change',{bubbles:true}));return f.size})()`));
};
const history=()=>ev(`(document.body.innerText.match(/(\\d+) (check-ins|edits)/)||[''])[0]`);
const state=()=>ev(`JSON.stringify({load:(document.body.innerText.match(/Loading document[^\\n]*/)||[''])[0],render:(document.body.innerText.match(/Rendering image|Cancel rendering/)||[''])[0],layers:(document.querySelector('[data-view-mode="composite"]')?.dataset.layersJson||'').length,dead:/Plugin Recovery/.test(document.body.innerText)})`);
await click(469,59);await sleep(6);await send("Input.dispatchKeyEvent",{type:"keyDown",key:"b",code:"KeyB",text:"b"},page);await send("Input.dispatchKeyEvent",{type:"keyUp",key:"b",code:"KeyB"},page);await sleep(2);
for(let k=0;k<60;k++){await drag(150+(k%10)*30,180+(k%6)*55,300+(k%7)*40,230+((k*3)%6)*55);await sleep(Number(before));if(k%10===9)console.log("strokes",k+1,await history(),await state())}
await sleep(30);console.log("state before reload",await history(),await state());await shot("saved");
const reloadedAt=Date.now();await send("Page.reload",{},page);
const seen:string[]=[];for(let i=0;i<40;i++){await sleep(1);const now=String(await state());if(seen.at(-1)?.split(" ",2)[1]!==now)seen.push(`${Math.round((Date.now()-reloadedAt)/1000)}s ${now}`);if(targets.filter(t=>t.type==="worker").length&&i>5)break}
const workers=()=>targets.filter(t=>t.type==="worker").slice(-4);
for(let round=0;round<2;round++){const live=workers();for(const t of live){try{await send("Profiler.enable",{},t.session);await send("Profiler.setSamplingInterval",{interval:500},t.session);await send("Profiler.start",{},t.session)}catch(e){t.dead=true}}
for(let i=0;i<Number(seconds);i++){await sleep(1);const now=String(await state());if(seen.at(-1)?.split(" ").slice(1).join(" ")!==now)seen.push(`${Math.round((Date.now()-reloadedAt)/1000)}s ${now}`)}
for(const t of live){if(t.dead)continue;try{const {profile}=await send("Profiler.stop",{},t.session);writeFileSync(`${out}-r${round}-${live.indexOf(t)}.cpuprofile`,JSON.stringify(profile))}catch(e){}}
await shot("round"+round)}
for(let i=0;i<120;i++){await sleep(1);const now=String(await state());if(seen.at(-1)?.split(" ").slice(1).join(" ")!==now)seen.push(`${Math.round((Date.now()-reloadedAt)/1000)}s ${now}`)}
console.log("timeline\n"+seen.join("\n"));
await shot("after");console.log("log",logs.slice(-6).join("\n"));await send("Target.closeTarget",{targetId});process.exit(0);
