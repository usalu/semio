import { expect, test } from "bun:test";
import fixture from "./🔣️.json";
import { observeSelectionCancellationV1, submissionIsCurrentV1, type SelectionOwnerV1 } from "../🟦️.ts";
for(const row of fixture.cases) test(row.name,()=>{
  const owner:SelectionOwnerV1={...fixture.owner,actor:fixture.witness.actor};
  expect(observeSelectionCancellationV1(owner,fixture.witness)).toBe(false);
  expect(observeSelectionCancellationV1(owner,{...fixture.witness,...row.patch,cancelling:true})).toBe(row.accepted);
});
test("missing admitted actor and absent or foreign capabilities stay gated",()=>{
  const owner:SelectionOwnerV1={...fixture.owner};
  expect(observeSelectionCancellationV1(owner,undefined)).toBe(false);
  expect(observeSelectionCancellationV1(owner,{...fixture.witness,cancelling:true})).toBe(false);
  expect(observeSelectionCancellationV1(owner,{...fixture.witness,appInstanceId:5})).toBe(false);
  expect(observeSelectionCancellationV1(owner,{...fixture.witness,cancelling:true})).toBe(false);
});
test("first cancelling witness uses the newly admitted actor",()=>{
  const retry:SelectionOwnerV1={...fixture.owner,operationId:"9007199254740994",actor:"user:b"};
  expect(observeSelectionCancellationV1(retry,{...fixture.witness,operationId:"0020000000000002",cancelling:true})).toBe(false);
  expect(observeSelectionCancellationV1(retry,{...fixture.witness,actor:"user:b",operationId:"0020000000000002",cancelling:true})).toBe(true);
});
test("old completion cannot retire its successor",()=>{
  expect(submissionIsCurrentV1({token:2},1)).toBe(false);
  expect(submissionIsCurrentV1({token:2},2)).toBe(true);
  expect(submissionIsCurrentV1(null,1)).toBe(false);
});
