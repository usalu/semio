import {beforeEach,expect,test} from "bun:test";
import {forgetNativeConsentV1,nativeConsentCheckV1,requireNativeConsentV1} from "../🟦️.ts";
import {isRepoErrorV1,renderRepoErrorV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/🚨️error/🟦️.ts";

beforeEach(forgetNativeConsentV1);

test("a pending consent refuses before the command starts with the retryable refusal in both languages",async()=>{
  const error=await requireNativeConsentV1("native-dependencies:cargo","/r",async()=>({state:"waiting",folder:"Documents"})).then(()=>undefined,reason=>reason);
  expect(isRepoErrorV1(error)).toBe(true);expect(error.code).toBe("consent");expect(error.key).toBe("process.execution.consent-waiting");
  expect(renderRepoErrorV1(error,"en")).toContain("macOS is waiting for you to allow access to your Documents folder");
  expect(renderRepoErrorV1(error,"de")).toContain("macOS wartet darauf, dass du den Zugriff auf deinen Ordner Documents erlaubst");
});

test("a refused folder refuses with the place, and a failing probe never blocks the command",async()=>{
  const denied=await requireNativeConsentV1("x","/r",async()=>({state:"denied",folder:"Desktop",place:"/r/inner"})).then(()=>undefined,reason=>reason);
  expect(denied.key).toBe("process.execution.consent-denied");expect(denied.values.place).toBe("/r/inner");
  await requireNativeConsentV1("x","/r",async()=>{throw new Error("probe broke");});
});

test("a healthy answer is remembered for thirty seconds per checkout and asked again afterwards or after forgetting",async()=>{
  let asked=0,clock=1000;const probe=async()=>{asked++;return{state:"ok",folder:"Documents"};};
  await requireNativeConsentV1("x","/r",probe,()=>clock);await requireNativeConsentV1("x","/r",probe,()=>clock+29_999);expect(asked).toBe(1);
  await requireNativeConsentV1("x","/other",probe,()=>clock);expect(asked).toBe(2);
  await requireNativeConsentV1("x","/r",probe,()=>clock+30_000);expect(asked).toBe(3);
  forgetNativeConsentV1();await requireNativeConsentV1("x","/r",probe,()=>clock+30_001);expect(asked).toBe(4);
});

test("a refusal is never remembered, so a granted consent is seen at the next command",async()=>{
  let state="waiting";const probe=async()=>({state,folder:"Documents"});
  await expect(requireNativeConsentV1("x","/r",probe)).rejects.toMatchObject({code:"consent"});
  state="ok";await requireNativeConsentV1("x","/r",probe);
});

test("the running-command check answers a verdict only for a waiting or denied consent and never throws",async()=>{
  const signal=new AbortController().signal;
  expect(await nativeConsentCheckV1("/r",async()=>({state:"waiting",folder:"Documents"}))(signal)).toEqual({state:"waiting",folder:"Documents"});
  expect(await nativeConsentCheckV1("/r",async()=>({state:"denied",folder:"Documents",place:"/r/x"}))(signal)).toEqual({state:"denied",folder:"Documents",place:"/r/x"});
  expect(await nativeConsentCheckV1("/r",async()=>({state:"ok",folder:"Documents"}))(signal)).toBeUndefined();
  expect(await nativeConsentCheckV1("/r",async()=>({state:"unprotected",folder:""}))(signal)).toBeUndefined();
  expect(await nativeConsentCheckV1("/r",async()=>{throw new Error("x");})(signal)).toBeUndefined();
});
