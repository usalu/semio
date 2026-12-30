import {expect,test} from 'bun:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {app,pins,appSource} from './ifc-refine-isolation-overlay.ts';
const input=readFileSync(app,'utf8');expect(createHash('sha256').update(input).digest('hex')).toBe(pins.get(app));
const source=appSource(input),start=source.indexOf('async function deriveIsolationPreview('),end=source.indexOf('function closeIsolation(',start);if(start<0||end<0)throw Error('missing helper');
const js=new Bun.Transpiler({loader:'ts'}).transformSync(source.slice(start,end));
const checkpoint=async(control:any)=>{control.signal.throwIfAborted();};
const frameModel=async(meshes:any[],control:any)=>{control.signal.throwIfAborted();return {center:[1,2,3],radius:7,work:meshes.length,bounds:{},meshBounds:new Map(),productBounds:new Map()};};
const derive=new Function('ifcCheckpoint','frameModel',js+';return deriveIsolationPreview;')(checkpoint,frameModel);
test('shared derived-view helper follows hierarchy and rebinds only fresh matching textures',async()=>{
 const a={productId:11n},b={productId:13n},c={productId:99n},ta={id:'a'},tb={id:'b'},tc={id:'c'};
 const current={spatial:{childrenById:new Map([['10',['11','12']],['12',['13']]])}},visible={meshes:[a,b,c],textures:new Map([[a,ta],[b,tb],[c,tc]])};
 const result=await derive(current,visible,new Map(),'10',{signal:new AbortController().signal});
 expect(result.meshes).toEqual([a,b]);expect([...result.textures.entries()]).toEqual([[a,ta],[b,tb]]);expect(result.center).toEqual([1,2,3]);expect(result.radius).toBe(7);expect(visible.meshes).toEqual([a,b,c]);
});
test('derived view refuses disappeared hierarchy and observes cancellation',async()=>{
 const current={spatial:undefined},visible={meshes:[],textures:new Map()};
 await expect(derive(current,visible,new Map(),'10',{signal:new AbortController().signal})).rejects.toThrow('visibility.empty-selection');
 const controller=new AbortController();controller.abort();await expect(derive(current,visible,new Map(),'10',{signal:controller.signal})).rejects.toThrow();
});
