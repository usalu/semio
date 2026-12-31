import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./🔣️.json" with {type:"json"};
import {SharedRequestActivation,InvocationCancellationScope,isCapturedRequest,trustCapturedRequest} from "../🟦️.ts";

test("shared waiters cancel only when the last owner leaves and retirement closes the birth",async()=>{
 const birth=Promise.withResolvers<string>();let starts=0,cancels=0;const shared=new SharedRequestActivation<string,string>(async()=>{starts++;return birth.promise;},()=>{cancels++;});
 const a=new AbortController(),b=new AbortController(),one=shared.ensure(a.signal,"a"),two=shared.ensure(b.signal,"b");
 expect(starts).toBe(fixture.shared.starts);a.abort();await expect(one).rejects.toBeDefined();expect(cancels).toBe(fixture.shared.cancelAfterFirst);
 b.abort();await expect(two).rejects.toBeDefined();expect(cancels).toBe(fixture.shared.cancelAfterLast);
 const retired=shared.retire();birth.resolve("actor");expect(await retired).toBe("actor");await expect(shared.ensure()).rejects.toBeDefined();
 using db=new Database(":memory:");expect(db.query<{v:number},[number]>("select ?1-1 as v").get(fixture.shared.waiters)!.v).toBe(cancels);
});
test("one aborted waiter does not cancel a shared successful activation",async()=>{
 const birth=Promise.withResolvers<string>();let cancelled=0;const shared=new SharedRequestActivation<string,string>(()=>birth.promise,()=>cancelled++),a=new AbortController();
 const one=shared.ensure(a.signal,"one"),two=shared.ensure(undefined,"two");a.abort();await expect(one).rejects.toBeDefined();birth.resolve("actor");expect(await two).toBe("actor");expect(await shared.ensure()).toBe("actor");expect(cancelled).toBe(0);expect(await shared.retire()).toBe("actor");
});
test("invocation cancellation remains scoped and finished claims retire",()=>{
 const scope=new InvocationCancellationScope<number>(),a=scope.begin(fixture.scope.abortedInstance),b=scope.begin(fixture.scope.otherInstance),c=scope.begin(fixture.scope.abortedInstance);c.finish();scope.abort(fixture.scope.abortedInstance);expect(a.signal.aborted).toBe(true);expect(b.signal.aborted).toBe(false);expect(c.signal.aborted).toBe(false);b.finish();a.finish();
});
test("a replacement waits for the cancelled birth and can itself be cancelled",async()=>{
 const first=Promise.withResolvers<string>();let starts=0;const shared=new SharedRequestActivation<string,string>(()=>++starts===1?first.promise:Promise.resolve("new"),()=>{});
 const old=new AbortController(),one=shared.ensure(old.signal,"old");old.abort();await expect(one).rejects.toBeDefined();
 const waiting=new AbortController(),cancelled=shared.ensure(waiting.signal,"waiting"),next=shared.ensure(undefined,"new");waiting.abort();await expect(cancelled).rejects.toBeDefined();expect(starts).toBe(1);
 first.resolve("old");expect(await next).toBe("new");expect(starts).toBe(2);expect(await shared.retire()).toBe("new");
});
test("retirement rejects a replacement waiting behind a cancelled birth",async()=>{
 const birth=Promise.withResolvers<string>(),shared=new SharedRequestActivation<string,string>(()=>birth.promise,()=>{}),first=new AbortController();
 const prior=shared.ensure(first.signal,"a");first.abort();await expect(prior).rejects.toBeDefined();const waiting=shared.ensure(undefined,"b"),retirement=shared.retire();await expect(waiting).rejects.toThrow("retired");birth.resolve("actor");expect(await retirement).toBe("actor");
});
test("a cancelled birth that succeeds late is cancelled again before replacement",async()=>{
 const birth=Promise.withResolvers<string>();let starts=0,owner=false,released=0;
 const shared=new SharedRequestActivation<string,string>(()=>++starts===1?birth.promise.then(value=>{owner=true;return value;}):Promise.resolve("new"),()=>{if(owner){owner=false;released++;}});
 const abort=new AbortController(),first=shared.ensure(abort.signal,"old");abort.abort();await expect(first).rejects.toBeDefined();const next=shared.ensure(undefined,"new");birth.resolve("old");expect(await next).toBe("new");expect(released).toBe(1);expect(owner).toBe(false);expect(await shared.retire()).toBe("new");
});
test("the initiating caller supplies activation mode",async()=>{
 const seen:string[]=[];const shared=new SharedRequestActivation<string,string>(async(key,mode)=>{seen.push(`${key}:${mode}`);return "actor";},()=>{});
 expect(await shared.ensure(undefined,"capability","deferred")).toBe("actor");expect(seen).toEqual(["capability:deferred"]);expect(await shared.retire()).toBe("actor");
});
test("captured signal trust is exact, scoped and invalidated by abort",()=>{
 const first=new AbortController(),other=new AbortController(),a=trustCapturedRequest(first.signal),b=trustCapturedRequest(first.signal);
 expect(isCapturedRequest(first.signal)).toBe(true);expect(isCapturedRequest(other.signal)).toBe(false);a();a();expect(isCapturedRequest(first.signal)).toBe(true);b();expect(isCapturedRequest(first.signal)).toBe(false);
 const release=trustCapturedRequest(first.signal);first.abort();expect(isCapturedRequest(first.signal)).toBe(false);release();
});

test("late successful deferred birth is discarded before normal replacement", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), modes:string[] = [];
  let cancels = 0; const started = Promise.withResolvers<void>();
  const shared = new SharedRequestActivation<string, undefined>((_, mode) => { modes.push(mode); if (modes.length === 2) started.resolve(); return modes.length === 1 ? first.promise : second.promise; }, () => { cancels++; });
  const deferred = shared.ensure(undefined, undefined, "deferred"), normal = shared.ensure(undefined, undefined, "normal");
  first.resolve("stale");
  await started.promise;
  second.resolve("current");
  expect(await Promise.all([deferred, normal])).toEqual(["current", "current"]);
  expect(modes).toEqual(["deferred", "normal"]);
  expect(cancels).toBe(2);
  expect(await shared.retire()).toBe("current");
});

test("retirement promptly rejects active claimants while owning late birth", async () => {
  const first = Promise.withResolvers<string>(); let cancels = 0;
  const shared = new SharedRequestActivation<string>(() => first.promise, () => { cancels++; });
  const pending = shared.ensure(), retirement = shared.retire();
  await expect(pending).rejects.toThrow("request-activation.retired");
  expect(cancels).toBe(1);
  first.resolve("actor");
  expect(await retirement).toBe("actor");
  expect(cancels).toBe(1);
  await expect(shared.ensure()).rejects.toThrow("request-activation.retired");
});

test("a deferred waiter may cancel after supersession without cancelling the normal owner", async () => {
  const first = Promise.withResolvers<string>(), second = Promise.withResolvers<string>(), controller = new AbortController();
  const modes:string[]=[];let cancels=0; const started = Promise.withResolvers<void>();
  const shared = new SharedRequestActivation<string>((_, mode) => {modes.push(mode);if(modes.length===2)started.resolve();return modes.length===1?first.promise:second.promise;},()=>{cancels++;});
  const deferred = shared.ensure(controller.signal, undefined, "deferred").catch(()=>"cancelled");
  const normal = shared.ensure();
  controller.abort();
  first.resolve("stale");
  expect(await deferred).toBe("cancelled");
  await started.promise;
  second.resolve("current");
  expect(await normal).toBe("current");
  expect(cancels).toBe(2);
});
