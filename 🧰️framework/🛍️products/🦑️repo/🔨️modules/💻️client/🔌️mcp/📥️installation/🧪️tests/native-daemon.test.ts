import {expect,test} from "bun:test";
import {chmodSync,existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {stageNativeDaemonAfterInstallV1} from "../🟦️.ts";

const daemon=(ok:boolean):string=>`#!/bin/sh\nif [ "$1 $2" = "replica self-check" ]; then echo '{"ok":${ok}}'; ${ok?"exit 0":"exit 1"}; fi\n`;

test("an install hands its generation to the fleet daemon of this worktree only, by a fresh file after the self-check, and never fails because of it",async()=>{
 const base=mkdtempSync(join(tmpdir(),"native-daemon-")),entry=join(base,"entry"),worktree=join(base,"worktree"),binary=join(base,"repo"),broken=join(base,"broken"),environment={SEMIO_FLEET_ENTRY_DIR:entry};
 try{
  writeFileSync(binary,daemon(true));chmodSync(binary,0o755);writeFileSync(broken,daemon(false));chmodSync(broken,0o755);
  const lines:string[]=[];
  expect(await stageNativeDaemonAfterInstallV1(binary,worktree,environment,line=>lines.push(line))).toBe(false);
  expect(lines[0]).toContain("keinen Flotten-Daemon");
  expect(existsSync(join(entry,"native","repo"))).toBe(false);
  mkdirSync(entry,{recursive:true});writeFileSync(join(entry,"entry.json"),JSON.stringify({worktree:join(base,"other")}));
  expect(await stageNativeDaemonAfterInstallV1(binary,worktree,environment,line=>lines.push(line))).toBe(false);
  expect(existsSync(join(entry,"native","repo"))).toBe(false);
  writeFileSync(join(entry,"entry.json"),JSON.stringify({worktree}));
  expect(await stageNativeDaemonAfterInstallV1(binary,worktree,environment,line=>lines.push(line))).toBe(true);
  expect(readFileSync(join(entry,"native","repo"),"utf8")).toBe(daemon(true));
  expect(readFileSync(join(entry,"native","repo.digest"),"utf8")).toHaveLength(64);
  expect(lines.some(line=>line.startsWith("[repo] The native binary"))).toBe(true);
  lines.length=0;
  expect(await stageNativeDaemonAfterInstallV1(broken,worktree,environment,line=>lines.push(line))).toBe(false);
  expect(readFileSync(join(entry,"native","repo"),"utf8")).toBe(daemon(true));
  expect(lines.join("\n")).toContain("behält seine Binärdatei");
  expect(await stageNativeDaemonAfterInstallV1(join(base,"absent"),worktree,environment,line=>lines.push(line))).toBe(false);
 }finally{rmSync(base,{recursive:true,force:true});}
});
