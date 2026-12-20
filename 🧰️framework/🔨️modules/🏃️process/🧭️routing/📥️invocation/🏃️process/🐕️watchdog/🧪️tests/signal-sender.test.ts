import {expect,test} from "bun:test";
import {mkdtempSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {recordKillV1} from "../../../../../🎛️owned-execution/🪦️death-note/🟦️.ts";
import {scriptProcessSignalSenderNoticeV1} from "../🟦️.ts";
import {signalSenderNoticeV1} from "../../🟦️.ts";

test("a signal with a kill record names its sender in English and German",()=>{
 const text=scriptProcessSignalSenderNoticeV1({signal:"SIGTERM",pid:46047,ppid:1,journal:"cancelled [cancellation, SIGTERM] (pid 7, repo run, 2 s earlier)"},["en","de"]);
 expect(text).toContain("SIGTERM was sent to this process (pid 46047) by cancelled");expect(text).toContain("SIGTERM wurde diesem Prozess (pid 46047) von cancelled");expect(text.split("\n").filter(Boolean)).toHaveLength(2);
});
test("a signal without any record says that no repo tool sent it and names the parent, in both languages",()=>{
 const text=scriptProcessSignalSenderNoticeV1({signal:"SIGTERM",pid:46047,ppid:3238,parent:"claude"},["en","de"]);
 expect(text).toContain("by no repo tool");expect(text).toContain("parent 3238 claude");expect(text).toContain("von keinem repo-Werkzeug");expect(text).toContain("Elternprozess 3238 claude");
});
test("the journal of the host is read for exactly this pid: a record names the sender, no record names the outside",()=>{
 const directory=mkdtempSync(join(tmpdir(),"sender-"));
 expect(signalSenderNoticeV1("SIGTERM",["en"],4711,1,directory)).toContain("by no repo tool");
 recordKillV1({reason:"cancelled",target:4711,signal:"SIGTERM"},directory);
 const named=signalSenderNoticeV1("SIGTERM",["en","de"],4711,1,directory);
 expect(named).toContain("was sent to this process (pid 4711) by cancelled");expect(named).toContain("wurde diesem Prozess (pid 4711) von");
 expect(signalSenderNoticeV1("SIGTERM",["en"],4712,1,directory)).toContain("by no repo tool");
});
