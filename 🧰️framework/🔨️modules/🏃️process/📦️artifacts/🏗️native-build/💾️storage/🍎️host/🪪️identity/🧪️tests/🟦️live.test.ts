import {expect,test} from "bun:test";
import {realpathSync} from "node:fs";
import {userInfo} from "node:os";
import {declareBuildTestEnvelopeV1,withBuildTestInvocationV1} from "@semio-tech/process/testing/invocation";
import {createIssuedResourceControlV1} from "../../../../../../🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import {readDarwinHostContainerObservationV1} from "../🟦️.ts";

declareBuildTestEnvelopeV1({owner:"test:darwin-host-live",maximumElapsedMilliseconds:45000,capabilities:{}});

test("Darwin identity uses real owned subprocesses with their original signals",async()=>{
 if(process.platform!=="darwin")return;
 await withBuildTestInvocationV1(async original=>{
  const control=createIssuedResourceControlV1(original,"test:darwin-host-live",0);
  const observed=await readDarwinHostContainerObservationV1(realpathSync(userInfo().homedir),control);
  expect(observed.containerUuid).toMatch(/^[0-9A-F-]{36}$/u);
  expect(observed.volumeUuid).toMatch(/^[0-9A-F-]{36}$/u);
  expect(observed.volumeDevice).toMatch(/^disk[0-9]+(?:s[0-9]+)+$/u);
 });
},45000);
