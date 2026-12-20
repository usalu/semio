/** 🪦️ Contract: the line of a vanished stage process names the stop its own supervisor recorded as the cause, and only without such a stop blames an outside SIGKILL or memory pressure.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{readyVanishedLineV1,readyWrapperCrashOfV1}from"../../🟦️.ts";

test("a vanished stage that the supervisor stopped names the recorded reason in both languages and does not blame memory pressure",()=>{
 const line=readyVanishedLineV1(3750,0,{supervisor:13989,reason:"restart"});
 expect(line).toContain('stopped its tree for the reason "restart"');expect(line).toContain("not memory pressure");
 expect(line).toContain('aus dem Grund "restart" angehalten');expect(line).toContain("kein Speicherdruck");
 expect(line).not.toContain("sent no signal");
});

test("a vanished stage without a recorded stop says that no signal was sent and lists the outside causes",()=>{
 const line=readyVanishedLineV1(3750,4,undefined);
 expect(line).toContain("sent no signal");expect(line).toContain("memory pressure");expect(line).toContain("sandte kein Signal");expect(line).toContain("last seen alive 4 s ago");
});

const crashed=[
 "28 |  const deferred=():boolean=>{const stage=String(row().stage??\"\");return readyWrapperDiskDeferredV1({green:policy.stages.some(entry=>entry.name===stage)});};",
 "TypeError: undefined is not an object (evaluating 'policy.stages.some')",
 "      at deferred (/Users/x/semio/🧰️framework/🛰️sidecar/🚦️ready/🏃️wrapper/🟦️.ts:28:120)",
 "Bun v1.4.2 (macOS arm64)"
];

test("a log that ends in a crash of the wrapper names the error and blames neither memory pressure nor a SIGKILL",()=>{
 const crash=readyWrapperCrashOfV1(["[semio] starting",...crashed]);
 expect(crash).toBe("TypeError: undefined is not an object (evaluating 'policy.stages.some')");
 const line=readyVanishedLineV1(98748,7,undefined,crash);
 expect(line).toContain("its wrapper crashed (TypeError");expect(line).toContain("not an outside SIGKILL or memory pressure");expect(line).toContain("Wrapper ist abgestürzt");
 expect(line).not.toContain("sent no signal");expect(line).toContain("last seen alive 7 s ago");
});

test("only a crash banner after an error that names the wrapper is a wrapper crash",()=>{
 expect(readyWrapperCrashOfV1([])).toBeNull();
 expect(readyWrapperCrashOfV1(["Bun v1.4.2 (macOS arm64)"])).toBeNull();
 expect(readyWrapperCrashOfV1(["TypeError: x","      at run (/Users/x/semio/some/other/file.ts:1:1)","Bun v1.4.2 (macOS arm64)"])).toBeNull();
 expect(readyWrapperCrashOfV1(crashed.slice(0,3))).toBeNull();
});
