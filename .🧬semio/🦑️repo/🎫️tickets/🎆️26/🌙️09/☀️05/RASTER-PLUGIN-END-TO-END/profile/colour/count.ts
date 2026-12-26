import {writeFileSync} from "node:fs";
let [port,url,w,h,type,settle,seconds,out,mode="import",before="25",ops=""]=process.argv.slice(2);
const v=await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
const ws=new WebSocket(v.webSocketDebuggerUrl);await new Promise(r=>ws.onopen=r);
let id=0;const wait=new Map<number,any>();const targets:any[]=[];const logs:string[]=[];
const send=(method:string,params:any={},sessionId?:string)=>new Promise<any>((ok,no)=>{const n=++id;wait.set(n,[ok,no]);ws.send(JSON.stringify({id:n,method,params,sessionId}))});
ws.onmessage=e=>{const m=JSON.parse(e.data as string);if(m.id){const p=wait.get(m.id);wait.delete(m.id);m.error?p[1](new Error(JSON.stringify(m.error))):p[0](m.result);return}
 if(m.method==="Target.attachedToTarget"){const s=m.params;targets.push({session:s.sessionId,type:s.targetInfo.type,url:s.targetInfo.url});send("Target.setAutoAttach",{autoAttach:true,waitForDebuggerOnStart:false,flatten:true},s.sessionId).catch(()=>{});send("Runtime.enable",{},s.sessionId).catch(()=>{})}
 if(m.method==="Runtime.consoleAPICalled"&&["error","warning"].includes(m.params.type))logs.push(m.params.args.map((a:any)=>a.value??a.description).join(" ").slice(0,200));};
const sleep=(s:number)=>new Promise(r=>setTimeout(r,s*1000));
const {browserContextId}=await send("Target.createBrowserContext");const {targetId}=await send("Target.createTarget",{url:"about:blank",browserContextId});
const {sessionId:page}=await send("Target.attachToTarget",{targetId,flatten:true});
await send("Page.enable",{},page);await send("Runtime.enable",{},page);
await send("Target.setAutoAttach",{autoAttach:true,waitForDebuggerOnStart:false,flatten:true},page);
await send("Emulation.setDeviceMetricsOverride",{width:1024,height:768,deviceScaleFactor:1,mobile:false},page);
await send("Page.navigate",{url},page);await sleep(6);await send("Runtime.evaluate",{expression:"[...document.querySelectorAll('button')].find(b=>/Try anyway/.test(b.textContent))?.click()"},page);await sleep(20);
const ev=async(x:string)=>{const r=await send("Runtime.evaluate",{expression:x,awaitPromise:true,returnByValue:true},page);return r.exceptionDetails?JSON.stringify(r.exceptionDetails).slice(0,300):r.result.value};
const click=async(x:number,y:number)=>{await send("Input.dispatchMouseEvent",{type:"mouseMoved",x,y},page);for(const type of["mousePressed","mouseReleased"])await send("Input.dispatchMouseEvent",{type,x,y,button:"left",clickCount:1},page)};
const shot=async(n:string)=>{const r=await send("Page.captureScreenshot",{format:"jpeg",quality:60},page);writeFileSync(`${out}-${n}.jpg`,Buffer.from(r.data,"base64"))};
await shot("start");
await ev(`window.__inputs=[];{const oc=HTMLInputElement.prototype.click;HTMLInputElement.prototype.click=function(){if(this.type==='file'){window.__inputs.push(this);return}return oc.call(this)};window.showOpenFilePicker=undefined}`);
const stock=()=>ev(`JSON.stringify({busy:(document.body.innerText.match(/Completed units: \\d+/)||[''])[0],load:(document.body.innerText.match(/Loading document[^\\n]*/)||[''])[0],dead:/Plugin Recovery/.test(document.body.innerText)})`);
const drag=async(x0:number,y0:number,x1:number,y1:number)=>{await send("Input.dispatchMouseEvent",{type:"mouseMoved",x:x0,y:y0},page);await send("Input.dispatchMouseEvent",{type:"mousePressed",x:x0,y:y0,button:"left",buttons:1,clickCount:1},page);for(let i=1;i<=24;i++){await send("Input.dispatchMouseEvent",{type:"mouseMoved",x:x0+(x1-x0)*i/24,y:y0+(y1-y0)*i/24,button:"left",buttons:1},page);await sleep(0.012)}await send("Input.dispatchMouseEvent",{type:"mouseReleased",x:x1,y:y1,button:"left",clickCount:1},page)};
const importImage=async()=>{await click(13,14);await sleep(1);await click(80,89);await sleep(2);
 const size=await ev(`(async()=>{const w=${w},h=${h},c=new OffscreenCanvas(w,h),g=c.getContext('2d'),d=g.createImageData(w,h),a=d.data;for(let y=0,i=0;y<h;y++)for(let x=0;x<w;x++,i+=4){a[i]=(x/w*255+((x*7+y*13)%17))|0;a[i+1]=(y/h*255)|0;a[i+2]=(128+100*Math.sin(x/60)*Math.cos(y/45))|0;a[i+3]=255}if('${type}'==='jpeg'){let s=(Date.now()&0xffffff)|1;for(let i=0;i<a.length;i+=4){s=(s*1103515245+12345)&0x7fffffff;const n=((s>>16)&63)-32;a[i]+=n;a[i+1]+=n;a[i+2]-=n}}g.putImageData(d,0,0);const b=await c.convertToBlob({type:'image/${type}',quality:0.9});const f=new File([b],'gen.${type}',{type:'image/${type}'});const inp=[...window.__inputs,...document.querySelectorAll('input[type=file]')].pop();if(!inp)return 'no input';const t=new DataTransfer();t.items.add(f);inp.files=t.files;inp.dispatchEvent(new Event('input',{bubbles:true}));inp.dispatchEvent(new Event('change',{bubbles:true}));return f.size})()`);
 console.log("import file",size);
};
const cpu=async()=>(await send("SystemInfo.getProcessInfo")).processInfo.filter((p:any)=>p.type==="renderer").reduce((a:number,p:any)=>a+p.cpuTime,0);
const quiet=async(limit=900)=>{const t=Date.now();let last=await cpu(),lastAt=Date.now(),busyUntil=Date.now(),q=0;while((Date.now()-t)/1000<limit){await sleep(1);const c=await cpu(),n=Date.now();const load=(c-last)/((n-lastAt)/1000);last=c;lastAt=n;if(load>0.15){q=0;busyUntil=n}else if(++q>=6)break}return Math.round((busyUntil-t)/100)/10};
const find=(label:string)=>ev(`JSON.stringify([...document.querySelectorAll('button,[role="button"],[role="menuitem"],[role="treeitem"],div,span')].filter(e=>e.childElementCount<=3&&(e.textContent||'').trim()===${JSON.stringify(label)}&&e.getBoundingClientRect().width>0).map(e=>{e.scrollIntoView({block:"center"});const r=e.getBoundingClientRect();return [r.x+r.width/2,r.y+r.height/2]}).at(-1)||null)`);
const press=async(label:string,menu?:[number,number])=>{if(menu){await click(menu[0],menu[1]);await sleep(3)}await find(label);await sleep(1.5);const p=JSON.parse(String(await find(label)));if(!p)return false;await click(p[0],p[1]);return true};
const key=async(k:string,vk:number)=>{for(const type of["keyDown","keyUp"])await send("Input.dispatchKeyEvent",{type,key:k,code:k,windowsVirtualKeyCode:vk,...(type==="keyDown"&&k==="Enter"?{text:"\r"}:{})},page)};
const undo=async()=>{for(const type of["rawKeyDown","keyUp"])await send("Input.dispatchKeyEvent",{type,key:"z",code:"KeyZ",modifiers:2,windowsVirtualKeyCode:90},page)};
await quiet(120);for(let k=0;k<Number(mode);k++){await importImage();console.log("import",k+1,"s",await quiet());await shot("import"+k)}
for(const step of ops.split(",")){const [name,label,mx,my]=step.split(":");
 if(name.startsWith('img')){w=h=name.slice(3);await importImage();console.log('import',name,'s',await quiet(),logs.splice(0).join(' || ').slice(0,300));await click(560,14);await sleep(5);await shot(name+'-layers');await click(560,14);await sleep(2);continue}
 let ok=true;const live=[{session:page,type:"page"},...targets.filter(t=>t.type==="worker")];const profiled=name.endsWith("!");
 if(label!=="undo"){if(mx){await click(Number(mx),Number(my));await sleep(4)}await find(label);await sleep(2)}
 if(profiled)for(const t of live){try{await send("Profiler.enable",{},t.session);await send("Profiler.setSamplingInterval",{interval:1000},t.session);await send("Profiler.start",{},t.session)}catch(e){}}
 if(name.startsWith("resize")){const at=JSON.parse(String(await find("Image width")));if(at){await click(787,at[1]);await sleep(1);for(const type of["rawKeyDown","keyUp"])await send("Input.dispatchKeyEvent",{type,key:"a",code:"KeyA",modifiers:4,windowsVirtualKeyCode:65,commands:type==="rawKeyDown"?["selectAll"]:[]},page);await send("Input.insertText",{text:String(Math.round(Number(w)*0.7))},page);await key("Enter",13);await sleep(8)}}
 let target=label;if(label.endsWith("…")){ok=await press(label);await sleep(4);target="Execute";await find(target);await sleep(2)}
 await ev(`window.__g={writes:[],frames:[]};{const w=GPUQueue.prototype.writeTexture;GPUQueue.prototype.writeTexture=function(d,data,l,size){const t=performance.now();const r=w.apply(this,arguments);window.__g.writes.push([t,(size.width??size[0])*(size.height??size[1])]);return r};const raf=window.requestAnimationFrame;window.requestAnimationFrame=cb=>raf.call(window,ts=>{const t=performance.now();cb(ts);const d=performance.now()-t;if(d>5)window.__g.frames.push([t,d])})}`);
 const before=await ev("performance.now()");
 if(label==="undo")await undo();else ok=await press(target);
 const s=ok?await quiet():-1;console.log("gpu",await ev(`(()=>{const g=window.__g,b=${before};const big=g.writes.filter(w=>w[1]>1e6);const f=g.frames.map(x=>x[1]);return JSON.stringify({writes:g.writes.length,bigWrites:big.length,bigPixels:big.slice(0,3).map(w=>w[1]),bigAt:big.map(w=>Math.round((w[0]-b)/1000)),frames:f.length,frameSeconds:Math.round(f.reduce((a,c)=>a+c,0)/100)/10,over200ms:f.filter(x=>x>200).length,longest:Math.round(Math.max(0,...f))})})()`));console.log("op",name,"s",s,ok?"":"NOT FOUND",logs.splice(0).join(" || ").slice(0,400));await shot(name.replace("!",""));
 if(profiled){let i=0;for(const t of live){try{const {profile}=await send("Profiler.stop",{},t.session);writeFileSync(`${out}-${name.replace("!","")}-w${i++}.cpuprofile`,JSON.stringify(profile))}catch{}}}}
console.log("log",logs.slice(-6).join("\n"));await send("Target.closeTarget",{targetId});await send("Target.disposeBrowserContext",{browserContextId});process.exit(0);
