"""🎨 Extend the retained SurfaceView browser fixture through the registered Canvas2dHost."""
from pathlib import Path

ticket=Path(__file__).parent
entry=(ticket/"editor-composed-surface-entry-dec13.ts").read_text()
path="../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🟦️.tsx"
entry=f'import {{ Canvas2dHost }} from "{path}";\n'+entry

def replace(old,new):
    global entry
    assert entry.count(old)==1,old[:150]
    entry=entry.replace(old,new)

replace('const updatedFrame = JSON.stringify({...valid, leading:[{id:"Änderung"}]});',
'''const updatedFrame = JSON.stringify({...valid, leading:[{id:"Änderung"}],
    patches:[{id:"a",transform:[2,0,1,3,13,7]}]});''')
replace('  document.body.appendChild(rootNode);',
'''  rootNode.style.cssText="width:64px;height:64px";
  const style = document.createElement("style");
  style.textContent=".semio-canvas-2d-host,.semio-canvas-2d-host > div,.semio-canvas-2d-host canvas {width:64px!important;height:64px!important;display:block}";
  document.head.appendChild(style);
  document.body.appendChild(rootNode);''')
replace('''    return createElement("output", {id:"host"}, JSON.stringify({revision:scene.cameraX,layers:scene.layersJson,sources:scene.rasterSourcesJson,frame:scene.canvasFrame ?? null}));''',
'''    return createElement("div", {},
      createElement("output", {id:"host",style:{display:"none"}}, JSON.stringify({revision:scene.probeRevision,layers:scene.layersJson,sources:scene.rasterSourcesJson,frame:scene.canvasFrame ?? null})),
      createElement(Canvas2dHost, props));''')
replace('const spine={cameraX:revision+1,cameraY:0,zoom:1,','const spine={cameraX:0,cameraY:0,zoom:1,probeRevision:revision+1,')
replace('  try {\n    put(firstSource,0,firstFrame);',
'''  const pixel = (x:number,y:number) => {
    const canvas = rootNode.querySelector("canvas");
    if (!canvas || canvas.width<64 || canvas.height<64) return [];
    return Array.from(canvas.getContext("2d")?.getImageData(x,y,1,1).data ?? []);
  };
  const rgba = (r:number,g:number,b:number) => JSON.stringify([r,g,b,255]);
  try {
    put(firstSource,0,firstFrame);''')
replace('    put(firstSource,-1,updatedFrame);',
'''    await wait(()=>JSON.stringify(pixel(39,40))===rgba(255,0,0),"visible first raster");
    put(firstSource,-1,updatedFrame);''')
replace('    put(firstSource,-1,ordinaryOverlay);',
'''    await wait(()=>JSON.stringify(pixel(47,40))===rgba(255,0,0) && JSON.stringify(pixel(39,40))!==rgba(255,0,0),"visible affine patch");
    put(firstSource,-1,ordinaryOverlay);''')
replace('    return {cases:10,requests:requests.length,baseHash,recordId:observed().frame.surfaceId};',
'''    await wait(()=>JSON.stringify(pixel(39,40))===rgba(0,0,255),"visible replacement raster");
    return {cases:13,requests:requests.length,baseHash,recordId:observed().frame.surfaceId,rendererPixel:pixel(39,40)};''')
replace('retire(); rootNode.remove();','retire(); rootNode.remove(); style.remove();')
replace('leading:[{id:"Grün"}]', 'leading:[{id:"meta:utility",role:"meta",utility:"editNodes"},{id:"Grün"}]')
replace('  const interp = {store, onAction:()=>undefined};', '  const calls: any[] = [];\n  const interp = {store, onAction:(action: any)=>{calls.push(action);}};')
replace('    return {cases:13,requests:requests.length,baseHash,recordId:observed().frame.surfaceId,rendererPixel:pixel(39,40)};',
"""    const hasSparse=typeof input.raw.sparseFrame==="string";
    let sparseParses=0;
    let restoredPathCompiles=0;
    let editedPathCompiles=0;
    const [sampleX,sampleY]:readonly [number,number]=input.raw.pixel ?? [28,16];
    if(hasSparse) {
      const parse=JSON.parse;
      const NativePath2D=globalThis.Path2D;
      globalThis.Path2D=new Proxy(NativePath2D,{construct(target,args) {
        const path=args[0];
        if(typeof path==="string" && input.raw.commandReceiptSha256) {
          const values=path.trim().replaceAll(/\\s+/gu," ");
          if(values==="M 0 0 C 10 20 30 20 40 0") restoredPathCompiles++;
          if(values==="M 0 0 C 20 30 30 20 40 0") editedPathCompiles++;
        }
        return Reflect.construct(target,args);
      }});
      JSON.parse=(value:string,reviver?:Parameters<typeof parse>[1]) => {
        if(value===input.raw.sparseFrame) sparseParses++;
        return parse(value,reviver);
      };
      try {
      await wait(()=>JSON.stringify(pixel(sampleX,sampleY))!==rgba(255,0,0),"sparse baseline");
      put(secondSource,-1,input.raw.sparseFrame,{recordId:21});
      await wait(()=>observed()?.frame?.overlayText===input.raw.sparseFrame && JSON.stringify(pixel(sampleX,sampleY))===rgba(255,0,0),"native sparse patch paints red extension");
      put(secondSource,-1,firstFrame,{recordId:21});
      await wait(()=>observed()?.frame?.overlayText===firstFrame && JSON.stringify(pixel(sampleX,sampleY))!==rgba(255,0,0),"sparse frame resets to baseline");
      } finally { JSON.parse=parse; globalThis.Path2D=NativePath2D; }
    }
    (window as any).editorPointerProbe = { calls, done:false };
    await wait(()=>(window as any).editorPointerProbe.done,"pointer lifecycle");
    return {cases:15+Number(hasSparse),sparseParses,restoredPathCompiles,editedPathCompiles,requests:requests.length,baseHash,recordId:observed().frame.surfaceId,rendererPixel:pixel(39,40),
      pointer: calls.filter(row => row.action.startsWith("canvasPointer")).map(row=>({name:row.action,cancelled:row.args.cancelled ?? false,world:[row.args.worldX,row.args.worldY]}))};""")
(ticket/"editor-composed-canvas-entry-dec13.ts").write_text(entry)
