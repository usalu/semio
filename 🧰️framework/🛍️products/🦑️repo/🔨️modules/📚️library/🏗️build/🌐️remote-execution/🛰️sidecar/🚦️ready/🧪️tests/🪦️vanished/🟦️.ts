/** 🪦️ Contract: the line of a vanished stage process names the stop its own supervisor recorded as the cause, and only without such a stop blames an outside SIGKILL or memory pressure.
 * @see ../../🟦️.ts */
import{expect,test}from"bun:test";
import{readyVanishedLineV1}from"../../🟦️.ts";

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
