import{expect,test}from"bun:test";
import{creditedFixedDeadlineClockV1}from"../../🟦️.ts";
import{admissionWaitedMillisecondsV1,beginAdmissionWaitV1}from"../../🐕️watchdog/🟦️.ts";

/** ⏳️ The shared fixed-deadline clock gains exactly the admission wait since its start, never the wait before it. @see ../../🟦️.ts */
test("a fixed deadline clock is credited for admission waits since its start and only those",async()=>{
 const before=beginAdmissionWaitV1();await new Promise<void>(done=>setTimeout(done,30));before();
 const started=performance.now(),clock=creditedFixedDeadlineClockV1(Date.now()+200,200,started,admissionWaitedMillisecondsV1());
 const idle=clock();expect(idle).toBeGreaterThan(150);expect(idle).toBeLessThanOrEqual(200);
 const leave=beginAdmissionWaitV1();await new Promise<void>(done=>setTimeout(done,120));
 expect(clock()).toBeGreaterThan(idle-10);
 leave();await new Promise<void>(done=>setTimeout(done,50));
 const after=clock();expect(after).toBeGreaterThan(idle-80);expect(after).toBeLessThan(idle+10);
});
