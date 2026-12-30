import type {Browser} from "playwright";
import {join} from "node:path";
import {createHash} from "node:crypto";
import {python} from "./command-python.ts";
import {consoleVerdict,out,runSteps,session,uiControl,verdicts} from "./journey-kit.ts";
const sizes=[[220,160],[260,150],[180,200],[280,130]];
const expected={column:[[0,0],[0,176],[0,342],[0,558]],spread:[[0,0],[236,0],[40,176],[236,176]],cover:[[296,0],[20,176],[296,176],[0,392]]};
async function run(browser:Browser,locale:"en"|"de"){
 const pane=await session(browser,locale==="en"?"en-US":"de-DE","page-pick-"+locale),e:any={phase:"fixture",error:"",locale,modes:[]};
 try{
  const path=join(out,locale+"-page-pick.pdf"),r=Bun.spawnSync([...python,join(import.meta.dir,"page-pick-oracle.py"),path],{stdout:"pipe",stderr:"pipe",timeout:60000});if(r.exitCode!==0)throw Error(r.stderr.toString().slice(-1000));e.fixture=JSON.parse(r.stdout.toString());
  if(!(await pane.open(path,180000)).notice.startsWith("shell.documentTransfer.file-opened|"))throw Error("open failed");await pane.showTab("pdf.view");
  for(let n=0;n<9;n++)await (await uiControl(pane.page,"pdf-view-zoom-out")).click();
  const canvas=pane.page.locator(".semio-canvas-2d-host canvas").first();await canvas.waitFor({state:"visible",timeout:30000});
  const sample=async()=>{
   const result=await canvas.evaluate(node=>{const c=node as HTMLCanvasElement,ctx=c.getContext("2d"),box=c.getBoundingClientRect();if(!ctx||!c.width||!c.height)throw Error("canvas unreadable");const data=ctx.getImageData(0,0,c.width,c.height).data,groups=Array.from({length:4},()=>({minX:c.width,minY:c.height,maxX:-1,maxY:-1,count:0}));for(let y=0;y<c.height;y++)for(let x=0;x<c.width;x++){const i=(y*c.width+x)*4,r=data[i]!,g=data[i+1]!,b=data[i+2]!,a=data[i+3]!;if(a!==255)continue;let k=-1;if(r>230&&g<25&&b<25)k=0;else if(r<25&&g>230&&b<25)k=1;else if(r<25&&g<25&&b>230)k=2;else if(r>230&&g<25&&b>230)k=3;if(k<0)continue;const q=groups[k]!;q.minX=Math.min(q.minX,x);q.maxX=Math.max(q.maxX,x);q.minY=Math.min(q.minY,y);q.maxY=Math.max(q.maxY,y);q.count++}return groups.map(q=>({x:box.left+(q.minX+q.maxX+1)/2*box.width/c.width,y:box.top+(q.minY+q.maxY+1)/2*box.height/c.height,z:(q.maxX-q.minX+1)*box.width/c.width/20,count:q.count}))});
   if(result.some(q=>q.count<4||q.z<0.08))throw Error("four visible fixture markers required");return result;
  };
  const pageCount=()=>pane.page.locator('[data-ui-node-key="pdf-view-page-count"],[id$="/pdf-view-page-count"]').first();
  const click=async(point:{x:number,y:number})=>{const ok=await pane.page.evaluate(({x,y})=>document.elementFromPoint(x,y)?.matches(".semio-canvas-2d-host canvas")??false,point);if(!ok)throw Error("page point not on visible canvas");await pane.page.mouse.click(point.x,point.y)};
  const select=async(index:number)=>{const a=await sample(),m=a[index]!,s=sizes[index]!,point={x:m.x+(s[0]!/2-20)*m.z,y:m.y+(s[1]!/2-20)*m.z};await click(point);const want=locale==="en"?`${index+1} of 4`:`${index+1} von 4`;await pane.page.waitForFunction(({want})=>[...document.querySelectorAll('[data-ui-node-key="pdf-view-page-count"],[id$="/pdf-view-page-count"]')].some(n=>n.textContent?.trim()===want),{want},{timeout:20000});return {index:index+1,label:(await pageCount().textContent())?.trim(),point}};
  for(const name of ["column","spread","cover"] as const){
   e.phase=name;if(name==="spread")await (await uiControl(pane.page,"pdf-view-two-pages")).click();if(name==="cover")await (await uiControl(pane.page,"pdf-view-cover")).click();
   await pane.page.waitForTimeout(1000);let marks=await sample();const geom=expected[name],z=marks.reduce((v,m)=>v+m.z,0)/4;if(marks.some(m=>Math.abs(m.z-z)>0.08*z+0.02))throw Error("inconsistent page scales");
   for(let i=1;i<4;i++){const dx=(marks[i]!.x-marks[0]!.x)/z,dy=(marks[i]!.y-marks[0]!.y)/z;if(Math.abs(dx-(geom[i]![0]!-geom[0]![0]!))>5||Math.abs(dy-(geom[i]![1]!-geom[0]![1]!))>5)throw Error("rendered layout geometry mismatch")}
   const selections=[];for(const i of [0,1,2,3])selections.push(await select(i));
   const previous=name==="cover"?0:3;await select(previous);marks=await sample();
   let gap:{x:number,y:number};if(name==="column"){gap={x:marks[0]!.x+(sizes[0]![0]!/2-20)*z,y:(marks[0]!.y+(sizes[0]![1]!-20)*z+marks[1]!.y-20*z)/2}}else{const left=name==="spread"?0:1,right=name==="spread"?1:2;gap={x:(marks[left]!.x+(sizes[left]![0]!-20)*z+marks[right]!.x-20*z)/2,y:marks[left]!.y+(sizes[left]![1]!/2-20)*z}};
   await click(gap);await pane.page.waitForTimeout(400);const label=(await pageCount().textContent())?.trim(),want=locale==="en"?`${previous+1} of 4`:`${previous+1} von 4`;if(label!==want)throw Error("gutter selected a page");
   const screen=await pane.shot(locale+"-page-pick-"+name);e.modes.push({name,selections,gutter:{label,point:gap},screenshotSha256:createHash("sha256").update(screen).digest("hex")});
  }
  e.phase="complete";
 }catch(error){e.error=String(error).slice(0,1200)}finally{verdicts.push({step:locale+": mixed-size page picking",pass:e.phase==="complete",evidence:e});try{consoleVerdict(locale+" mixed-size page picking",pane)}finally{await pane.close()}}
}
await runSteps(["en","de"],{en:b=>run(b,"en"),de:b=>run(b,"de")});
