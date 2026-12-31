/** 🧱 Exercises the staged IFC2X3 wall-depth event in the actual edition owner. */
import {expect,test} from "bun:test";
import {registerWallDepthCandidate,wallDepthOwnerPath} from "./ifc2x3-wall-depth-owner-overlay.ts";
import sourceCases from "./ifc2x3-wall-depth-cases.json";
if(process.env.IFC_WALL_DEPTH_OVERLAY==="1")registerWallDepthCandidate();
const {Ifc2x3NameOwner}=await import(wallDepthOwnerPath);
const source=await Bun.file(sourceCases.fixture).text();
const control={signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}};
const product=270549n;

test("staged IFC2X3 wall depth shares the name history and preserves its authored lexeme",async()=>{
  const {owner}=Ifc2x3NameOwner.openSource(source),initial=owner.revision;
  const before=await owner.prepareWallDepth(initial,{product,value:"600.0"},control);
  expect(owner.revision).toBe(initial);
  expect(owner.canUndo).toBe(false);
  expect(before.representation).toBe(270545n);
  expect(before.scene.meshes[0].triangles).toHaveLength(12);
  await expect(owner.commitWallDepth(initial,"incorrect",control)).rejects.toThrow();
  before.scene.meshes[0].triangles.length=0;
  const committed=await owner.commitWallDepth(initial,before.token,control);
  expect(committed).toMatchObject({kind:"wall-depth",id:270541n,product,sourceOriginal:"450.",value:"600.0"});
  expect(committed.scene.meshes[0].triangles).toHaveLength(12);
  owner.setName(owner.revision,product,"Pending wall");
  await expect(owner.commitWallDepth(initial,before.token,control)).rejects.toThrow();
  expect(await owner.prepareWallDepthHistory(owner.revision,"undo",control)).toEqual({nonDepth:true});
  await owner.undoControlled(owner.revision,control);
  const undo=await owner.prepareWallDepthHistory(owner.revision,"undo",control);
  expect((await owner.commitWallDepth(owner.revision,undo.token,control)).value).toBe("450.");
  const redo=await owner.prepareWallDepthHistory(owner.revision,"redo",control);
  expect((await owner.commitWallDepth(owner.revision,redo.token,control)).value).toBe("600.0");
  expect(owner.canRedo).toBe(true);
});

test("cancelled and obsolete prepared writes do not reach history",async()=>{
  const {owner}=Ifc2x3NameOwner.openSource(source),initial=owner.revision;
  const unchanged=await owner.prepareWallDepth(initial,{product,value:"450."},control);
  expect(unchanged.unchanged).toBe(true);
  const pending=await owner.prepareWallDepth(initial,{product,value:"610."},control);
  const aborted=new AbortController();
  aborted.abort();
  await expect(owner.commitWallDepth(initial,pending.token,{...control,signal:aborted.signal})).rejects.toThrow();
  expect(owner.revision).toBe(initial);
  expect(owner.canUndo).toBe(false);
  owner.setName(initial,product,"Changed while preparing");
  await expect(owner.commitWallDepth(owner.revision,pending.token,control)).rejects.toThrow();
  expect(await owner.prepareWallDepthHistory(owner.revision,"undo",control)).toEqual({nonDepth:true});
});
