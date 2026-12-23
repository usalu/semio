/** 🧾️ One drawing with every newest field, carried through the guard, validation, SQLite, the clipboard and scene preparation in one model form. */
import {expect,test} from "bun:test";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
import type {ChildAdmissionGrant,ChildAdmissionSource} from "../../../../../../../../../../../🧰️framework/🔨️modules/🚪️io/🔌️ports/🧩️admission/🟦️.ts";
import fixture from "../🧫️fixtures/🧾️all-fields/🔣️.json";
import {drawingArtifactFixture} from "../🧫️fixtures/🟦️.ts";
import {parseDrawingLayerNode,type DrawingArtifact,type DrawingLayerNode} from "../../🧬️schema/🟦️.ts";
import {drawingWordNumbers} from "../../🧬️schema/🔢️words/🟦️.ts";
import {parseDrawingSnapshot} from "../../🧬️schema/📸️snapshot/🟦️.ts";
import {DRAWING_ADMITTER} from "../../🧬️schema/✅️validation/🟦️.ts";
import {drawSnapshotFromSqliteDatabase,drawSnapshotToSqliteDatabase} from "../../🚪️io/🪶️sqlite/📸️snapshot/🟦️.ts";
import {remapDrawingClipboard} from "../../✏️editor/📋️clipboard/🟦️.ts";
import {DocumentSceneJob} from "../../🧬️schema/🎬️scene/📋️prepare/🟦️.ts";
import {drive,owned,plain} from "../../🧬️schema/🎬️scene/🎨️paint/🧪️tests/🎟️funding/🟦️.ts";

const admitted=():DrawingArtifact=>drawingArtifactFixture(fixture.document);
const wire=(layers:readonly DrawingLayerNode[])=>drawingWordNumbers(layers);

test("the guard holds every authored number as a word and keeps the wire values",()=>{
  expect(wire(admitted().layers)).toEqual(fixture.document.layers);
});

test("the guard refuses plain numbers in compositing, typography, text path and crop",()=>{
  const [stroked,caption,masked]=admitted().layers as any[];
  expect(()=>parseDrawingLayerNode({...stroked,attributes:{...stroked.attributes,compositing:{blur:1}}})).toThrow();
  expect(()=>parseDrawingLayerNode({...caption,typography:{boxWidth:120}})).toThrow();
  expect(()=>parseDrawingLayerNode({...caption,path:{...caption.path,startOffset:4.5}})).toThrow();
  expect(()=>parseDrawingLayerNode({...masked.children[1],crop:{x:0,y:0,width:1,height:1}})).toThrow();
});

test("validation admits the document",()=>{
  const grant:ChildAdmissionGrant={maximumItems:64,maximumCopyBytes:16777216,maximumCapacityBytes:16777216,maximumReleaseBytes:16777216,maximumDepth:256};
  const source:ChildAdmissionSource=Object.freeze({identity:Object.freeze({}),projection:Object.freeze({}),value:admitted()});
  const {cursor}=DRAWING_ADMITTER.begin(grant);
  let step=cursor.advance(source,grant);
  for(let turn=0;!step.done&&turn<1_000_000;turn++)step=cursor.advance(source,grant);
  expect({done:step.done,error:step.error}).toEqual({done:true,error:undefined});
});

test("SQLite returns every field exactly",async()=>{
  const document=admitted();
  const snapshot=parseDrawingSnapshot({schema:document.schema,id:document.id,layers:document.layers,assets:fixture.document.assets,artboard:document.artboard});
  const bytes=await exportSqliteDatabase(await drawSnapshotToSqliteDatabase(snapshot));
  const restored=await drawSnapshotFromSqliteDatabase(await importSqliteDatabase(bytes));
  expect(wire(restored.layers)).toEqual(fixture.document.layers);
});

test("a clipboard paste keeps every field and follows renamed identities",()=>{
  const ids=["stroked","caption","masked","patterned","photo"];
  const pasted=remapDrawingClipboard({schema:"drawing.clipboard.v1",roots:[...admitted().layers],selected:["masked"],assets:fixture.document.assets as any},new Map(ids.map(id=>[id,`${id}-copy`])),new Map([["tile","tile-copy"]]));
  const [stroked,caption,masked]=wire(pasted!.roots) as any[];
  expect(stroked.attributes).toEqual(fixture.document.layers[0]!.attributes);
  expect(caption.path).toEqual({layerId:"stroked-copy",startOffset:4.5,side:"right"});
  expect(caption.typography).toEqual(fixture.document.layers[1]!.typography);
  expect(masked.attributes.compositing.mask).toEqual({mode:"alpha",source:"patterned-copy"});
  expect(masked.children[0].attributes.fill.asset).toBe("tile-copy");
  expect(masked.children[1].crop).toEqual({x:0.5,y:0,width:1.5,height:1});
});

test("scene preparation reads every field as numbers",()=>{
  const document=admitted();
  const job=new DocumentSceneJob(owned({schema:document.schema,id:document.id,layers:document.layers,assets:fixture.document.assets}) as any,fixture.limits,1e9);
  drive(job);
  const plan=plain(job.result()),node=(id:string)=>plan.nodes.find((entry:any)=>entry.id===id);
  expect(node("photo").content.crop).toEqual([0.5,0,1.5,1]);
  expect(node("caption").content.typography).toEqual(fixture.document.layers[1]!.typography);
  expect(node("caption").content.path.startOffset).toBe(4.5);
  expect(node("stroked").content.stroke.miterLimit).toBe(6);
  expect(node("stroked").content.stroke.dashOffset).toBe(1.5);
});
