/** 🎨️ Apply the neutral gesture records to the production Canvas painter. */
import { drawSceneNode, paintCompositedLayers } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts";
(window as any).paintGestureFixture = (f: any) => {
  const canvas=document.createElement("canvas"); [canvas.width,canvas.height]=f.size;
  const ctx=canvas.getContext("2d")!;
  const node=(l: any, dx=0, dy=0, grouped=true) => {
    const [x,y,w,h]=l.rect;
    return {id:l.id, groups:grouped ? l.group.map((id: string)=>({id,opacity:1,blendMode:"normal"})) : [], transform:[1,0,0,1,dx,dy], segments:[{kind:"move",to:[x,y]},{kind:"line",to:[x+w,y]},{kind:"line",to:[x+w,y+h]},{kind:"line",to:[x,y+h]},{kind:"close"}], fill:{kind:"solid",color:l.rgba.map((n: number)=>n/255)}};
  };
  const base=f.layers.map((l: any)=>node(l));
  const moved=f.layers.map((l: any)=>l.id===f.gesture.target ? node(l,...f.gesture.translate) : node(l));
  const preview=f.layers.find((l: any)=>l.id===f.gesture.target);
  const appended=[...base,node(preview,...f.gesture.translate,false)];
  const paint=(layers: any[],checks: any[],overlay: boolean) => {
    ctx.clearRect(0,0,canvas.width,canvas.height);
    const surfaces: CanvasRenderingContext2D[]=[];
    paintCompositedLayers(ctx,overlay ? [...layers,node(f.overlay)] : layers,(c,l)=>drawSceneNode(c,l,new Map()),(depth,w,h)=>{
      if(!surfaces[depth]) {const c=document.createElement("canvas");c.width=w;c.height=h;surfaces[depth]=c.getContext("2d")!;}
      return surfaces[depth]!;
    });
    return checks.map((c: any)=>Array.from(ctx.getImageData(c.point[0],c.point[1],1,1).data));
  };
  let reopened="";
  try { paint([...base,node(preview,...f.gesture.translate)],[],false); } catch (e) { reopened=(e as Error).message; }
  return {base:paint(base,f.checks.base,false),transformed:paint(moved,f.checks.transformed,true),appendOnly:paint(appended,f.checks.appendOnly,false),fallback:paint(base,f.checks.base,false),cancel:paint(base,f.checks.base,false),reopened};
};
