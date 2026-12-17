import {mkdirSync,mkdtempSync,rmSync,statSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {afterAll,expect,test} from "bun:test";
import {casLedgerShardV1,compactCasShardV1,foldCasShardV1} from "../🟦️.ts";

const root=mkdtempSync(join(tmpdir(),"cas-idle-"));
afterAll(()=>rmSync(root,{recursive:true,force:true}));

test("an idle compaction leaves the base segment untouched so it emits no file-system event",async()=>{
 const digest="a".repeat(64),directory=casLedgerShardV1(root,"aa"),base=join(directory,"base.jsonl");
 mkdirSync(directory,{recursive:true});
 writeFileSync(base,JSON.stringify({d:digest,t:5})+"\n");
 const past=new Date(1_000_000);utimesSync(base,past,past);
 const live=new Set([digest]),policy={ledgerQuietMs:1};
 await compactCasShardV1(root,"aa",live,await foldCasShardV1(root,"aa"),Date.now(),policy);
 expect(statSync(base).mtimeMs).toBe(past.getTime());
 await compactCasShardV1(root,"aa",new Set(),await foldCasShardV1(root,"aa"),Date.now(),policy);
 expect(statSync(base).size).toBe(0);
});
