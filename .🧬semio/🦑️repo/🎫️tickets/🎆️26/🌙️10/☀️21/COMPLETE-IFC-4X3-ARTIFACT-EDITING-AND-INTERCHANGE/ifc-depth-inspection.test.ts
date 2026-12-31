import {safeMetrePsets,safeMillimetrePsets,expectedColumnQto} from "./ifc-column-qto-regression-fixture.ts";
/** 📖 Verifies that inspecting the authored depth observes history without making changes. */
import {expect,test} from "bun:test";
import {resolve} from "node:path";
import {original} from "./ifc4-depth-proof.ts";
import {millimetrePsets} from "./ifc-r335-fixture.ts";
import cases from "./ifc-depth-inspection-cases.json";

const path=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts");
if(process.env.IFC_INSPECT_DEPTH_OVERLAY==="1")await import("./ifc-depth-inspection-overlay.ts");
const {Ifc4NameOwner}=await import(path);
const normal=()=>({signal:new AbortController().signal,yieldControl:async()=>{},progress:()=>{}});
const product=BigInt(cases.product);

test("inspection reports the exact STEP value and project scale at the current revision",async()=>{
  for(const row of cases.sources){
    const source=row.kind==="metre"?safeMetrePsets():safeMillimetrePsets();
    const {owner}=Ifc4NameOwner.openSource(source),control=normal(),initial=owner.revision;
    const witness=async(value:string)=>{
      const revision=owner.revision,hasUndo=owner.canUndo,hasRedo=owner.canRedo;
      expect(await owner.inspectColumnDepth(revision,product,control)).toEqual({
        revision,product,solid:BigInt(cases.solid),representation:BigInt(cases.representation),value,unit:{kind:"si",scale10:row.scale10},editScope:"quantities",
      });
      expect([owner.revision,owner.canUndo,owner.canRedo]).toEqual([revision,hasUndo,hasRedo]);
    };
    await witness(row.original);
    const prepared=await owner.prepareColumnDepth(initial,{product,value:row.edited},control);
    expect("token" in prepared).toBe(true);
    await witness(row.original);
    await owner.commitColumnDepth(initial,prepared.token,control);
    await witness(row.edited);
    await owner.undoControlled(owner.revision,control);
    await witness(row.original);
    await owner.redoControlled(owner.revision,control);
    await witness(row.edited);
  }
});

test("cancelled and obsolete inspections never expose a stale authored value",async()=>{
  const {owner}=Ifc4NameOwner.openSource(original()),initial=owner.revision,abort=new AbortController();
  const readOnly=await owner.inspectColumnDepth(initial,product,normal());expect(readOnly.value).toBe("3.");expect(readOnly.editScope).toBe("read-only");
  const control={...normal(),signal:abort.signal,progress:()=>abort.abort()};
  await expect(owner.inspectColumnDepth(initial,product,control)).rejects.toThrow();
  expect(owner.revision).toBe(initial);
  expect(owner.canUndo).toBe(false);
  let changed=false;
  await expect(owner.inspectColumnDepth(initial,product,{...normal(),yieldControl:async()=>{
    if(!changed){
      changed=true;
      owner.setName(owner.revision,product,"concurrent name");
    }
  }})).rejects.toThrow("ifc.depth.stale");
  expect(owner.revision).not.toBe(initial);
  await expect(owner.inspectColumnDepth(owner.revision,BigInt(cases.unsupported),normal())).rejects.toThrow("ifc.depth.unsupported");
});
