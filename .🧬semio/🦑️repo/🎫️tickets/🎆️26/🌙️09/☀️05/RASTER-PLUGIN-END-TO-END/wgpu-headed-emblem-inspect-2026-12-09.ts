import {chromium} from "playwright";
const browser=await chromium.launch({headless:false,args:["--enable-unsafe-webgpu","--ignore-gpu-blocklist"]});
const page=await (await browser.newContext({viewport:{width:1600,height:1050},locale:"en-US"})).newPage();
let transactions=0;page.on("console",m=>{const t=m.text();if(!t.includes("renderer frame transaction")||transactions++<50||transactions%500===0)console.log("INSPECT_CONSOLE",JSON.stringify({type:m.type(),text:t}));});
await page.addInitScript(()=>localStorage.setItem("SEMIO_RUNTIME_DIAGNOSTICS","1"));
await page.addInitScript(()=>{const Native=Worker;window.Worker=class extends Native {constructor(url:string|URL,options?:WorkerOptions){super(url,options);let frames=0;this.addEventListener("message",e=>{const d=e.data;if(d?.kind==="frame"&&(frames++<8||frames%500===0||d.quarantined||d.faultCode))console.log("INSPECT_WORKER_FRAME",JSON.stringify({frameSequence:d.frameSequence,generation:d.generation,progress:d.progress,nextDeadlineDelayMs:d.nextDeadlineDelayMs,requestFrame:d.requestFrame,workerStepVerdict:d.workerStepVerdict,quarantined:d.quarantined,faultCode:d.faultCode,faultDetail:d.faultDetail,duration:d.workerDurationMs,executingMs:d.workerExecutingMs}));else if(d?.kind==="fault")console.log("INSPECT_WORKER_FAULT",JSON.stringify(d));});}};});
page.on("pageerror",e=>console.log("INSPECT_PAGEERROR",e.message));
page.on("requestfailed",r=>console.log("INSPECT_REQUEST_FAILED",JSON.stringify({url:r.url(),failure:r.failure()})));
page.on("response",r=>{if(r.status()>=400)console.log("INSPECT_RESPONSE",JSON.stringify({url:r.url(),status:r.status()}));});
page.on("websocket",s=>console.log("INSPECT_WEBSOCKET",s.url()));
try {
 await page.goto("http://127.0.0.1:6161/?example=emblem-study",{waitUntil:"domcontentloaded",timeout:120000});
 await page.waitForSelector("[data-semio-os-ready],[data-semio-os-error]",{state:"attached",timeout:180000});
 await page.waitForFunction(()=>typeof (window as any).semioWgpuIntrospection?.dumpAccessibility==="function",null,{timeout:120000});
 await page.waitForTimeout(30000);
 const snapshot=async()=>page.evaluate(async()=>({accessibility:JSON.parse(await (window as any).semioWgpuIntrospection.dumpAccessibility()),chrome:JSON.parse(await (window as any).semioWgpuIntrospection.dumpChrome()),stats:JSON.parse(await (window as any).semioWgpuIntrospection.dumpFrameStats())}));
 console.log("INSPECT_INITIAL",JSON.stringify(await snapshot()));
 await page.setViewportSize({width:1500,height:1000});await page.mouse.move(600,400);await page.waitForTimeout(1000);await page.mouse.move(1,1);await page.waitForTimeout(10000);console.log("INSPECT_AFTER_RESIZE",JSON.stringify(await snapshot()));
 const buttons=page.getByRole("button",{name:/^(Demo|Emblem Study)$/});
 if(await buttons.count()) {
  const state=await snapshot(), nodes=state.accessibility.windows.flatMap((w:any)=>w.nodes);
  const trigger=nodes.find((n:any)=>n.key==="playground.navbar.fixture");
  if(!trigger?.rect)throw Error("Missing picker rectangle");
  const [x,y,w,h]=trigger.rect;await page.mouse.click(x+w/2,y+h/2);await page.waitForTimeout(2000);
  const opened=await snapshot();console.log("INSPECT_AFTER_POINTER",JSON.stringify(opened));
  const choices=opened.accessibility.windows.flatMap((win:any)=>win.nodes);
  const demo=choices.find((n:any)=>n.label==="Demo"&&n.rect&&n.key!=="playground.navbar.fixture");
  if(demo){const [dx,dy,dw,dh]=demo.rect;await page.mouse.click(dx+dw/2,dy+dh/2);await page.waitForTimeout(30000);console.log("INSPECT_AFTER_DEMO",JSON.stringify(await snapshot()));}
  else console.log("INSPECT_DEMO_OPTION","not present");

 }
} finally { await browser.close(); }
