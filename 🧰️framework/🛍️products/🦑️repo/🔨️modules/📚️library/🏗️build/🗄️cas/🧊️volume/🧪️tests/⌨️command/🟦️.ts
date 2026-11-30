/** 🧊️ Contract: `cache cas volume` leaves a legacy store untouched and says so in both languages, and `--reset` is accepted only by this verb's flag list. */
import {afterAll,expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {runCasCommandV1} from "../../../⌨️command/🟦️.ts";

const scratch:string[]=[],home=()=>{const made=mkdtempSync(join(tmpdir(),"cas-volume-command-"));scratch.push(made);return made;};
afterAll(()=>{for(const made of scratch)rmSync(made,{recursive:true,force:true});});
const ports={signal:new AbortController().signal,progress:async()=>undefined};

test.skipIf(process.platform!=="darwin")("a legacy store is refused with the typed line and stays on disk",async()=>{
 const base=home(),root=join(base,".cache","semio","cas"),lines:string[]=[];
 mkdirSync(join(root,"v1"),{recursive:true});
 const code=await runCasCommandV1(["volume"],{workspace:base,environment:{HOME:base},write:line=>lines.push(line)},ports);
 expect(code).toBe(1);expect(existsSync(join(root,"v1"))).toBe(true);
 expect(lines.join("\n")).toContain("repo cache cas volume --reset");expect(lines.join("\n")).toContain(" / ");
});

test("a flag the verb does not know is refused",async()=>{
 const base=home();
 await expect(runCasCommandV1(["volume","--bogus"],{workspace:base,environment:{HOME:base},write:()=>undefined},ports)).rejects.toThrow("Usage / Aufruf");
});
