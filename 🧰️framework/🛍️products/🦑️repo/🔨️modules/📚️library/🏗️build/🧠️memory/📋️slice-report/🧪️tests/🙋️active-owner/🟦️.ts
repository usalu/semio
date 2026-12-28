import{expect,test}from"bun:test";
import schema from"../../🧬️schema/🔣️.json";
import{sliceReadStepV1,describeSliceReadStepV1}from"../../🟨️.mjs";

/** 🙋️ Contract: the progress line of the inventory step names the owner in work, what is done to it and for how long, in both languages, so a read that stays on one owner says which one. */
test("the inventory progress names the active owner",async()=>{
 let activeOwner:object|undefined;
 await sliceReadStepV1("inventory",async()=>{
  const at=()=>describeSliceReadStepV1(performance.now())!.phase;
  expect(at()).not.toContain("@semio-tech/");
  activeOwner={owner:"@semio-tech/s-dev-composition",stage:"memo-check",elapsedMilliseconds:1234000};
  expect(at()).toContain("[@semio-tech/s-dev-composition: verifying recorded rows for 1234 s]");
  expect(at()).toContain("[@semio-tech/s-dev-composition: prüft aufgezeichnete Zeilen seit 1234 s]");
  activeOwner={owner:"@semio-tech/print",stage:"discovery",operation:"compile-closure",elapsedMilliseconds:5000};
  expect(at()).toContain("[@semio-tech/print: discovering (compile-closure) for 5 s]");
  activeOwner=undefined;
  expect(at()).not.toContain("@semio-tech/");
 },{},()=>({version:1,active:{phase:"scoped-discovery",elapsedMilliseconds:0},completed:[],...activeOwner&&{activeOwner}}));
 expect(Object.keys(schema.definitions.Steps.const.inventoryOwnerStages.de)).toEqual(Object.keys(schema.definitions.Steps.const.inventoryOwnerStages.en));
});
