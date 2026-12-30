import {test,expect} from 'bun:test';
import {JsonLayersCanvasSession} from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts';
test('double tap guest hit point stays at the touched document point',async()=>{
 let sent:any;let camera={x:100,y:80,zoom:1};
 const session=new JsonLayersCanvasSession(()=>'[]',camera,next=>{camera=next},async(action,args)=>{if(action==='canvasDoubleClick')sent=args});
 session.setSize(400,300,1);
 (session as any).viewReport={action:'view',centre:[0,160],painted:[0,160],margin:0,extent:[0,0,200,160],zoom:[0.1,10]};
 session.notePointerType('touch');session.doubleClick(100,150);
 for(let i=0;i<5;i++)await Promise.resolve();
 expect(camera.zoom).toBe(2);expect(sent?.worldX).toBe(0);expect(sent?.worldY).toBe(80);
 
});

test('mouse and centred touch retain the expected hit point',async()=>{
 for(const [kind,x,expected] of [['mouse',100,0],['touch',200,100]] as const){
  let sent:any;const session=new JsonLayersCanvasSession(()=>'[]',{x:100,y:80,zoom:1},()=>{},async(action,args)=>{if(action==='canvasDoubleClick')sent=args});
  session.setSize(400,300,1);(session as any).viewReport={action:'view',centre:[0,160],painted:[0,160],margin:0,extent:[0,0,200,160],zoom:[0.1,10]};session.notePointerType(kind);session.doubleClick(x,150);for(let i=0;i<5;i++)await Promise.resolve();expect(sent?.worldX).toBe(expected);
 }
});

import vectors from './touch-doubleclick-vectors.json';
test('neutral input vectors retain event coordinates and fit behavior',async()=>{for(const v of vectors){let sent:any;let camera={x:100,y:80,zoom:1};const s=new JsonLayersCanvasSession(()=>'[]',camera,next=>{camera=next},async(a,args)=>{if(a==='canvasDoubleClick')sent=args});s.setSize(400,300,1);(s as any).viewReport={action:'view',centre:[0,160],painted:[0,160],margin:0,extent:[0,0,200,160],zoom:[0.1,10]};s.notePointerType(v.kind);s.doubleClick(v.screen[0],v.screen[1]);for(let i=0;i<5;i++)await Promise.resolve();expect([sent.worldX,sent.worldY]).toEqual(v.expected);expect(camera.zoom).toBe(v.zoom)}});
