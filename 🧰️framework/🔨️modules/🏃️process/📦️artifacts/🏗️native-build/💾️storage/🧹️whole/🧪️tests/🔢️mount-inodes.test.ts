import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {lstatSync} from "node:fs";
import fixture from "./🔢️mount-inodes.json" with {type:"json"};
import {nativeRecomputableRetirementDetachedV1,nativeRecomputableRetirementMountV1} from "../🟦️.ts";

test("retirement preserves exact mount inode and distinguishes adjacent values",()=>{
 const mount=nativeRecomputableRetirementMountV1(import.meta.dir),actual=lstatSync(import.meta.dir,{bigint:true});
 expect(mount.ino).toBe(actual.ino);expect(mount.dev).toBe(actual.dev);expect(mount.mode).toBe(Number(actual.mode));
 const db=new Database(":memory:");try{for(const row of fixture.cases){const oracle=(db.query("select ? = ? as accepted").get(row.published,row.actual) as {accepted:number}).accepted===1;expect(oracle).toBe(row.accepted);expect(nativeRecomputableRetirementDetachedV1({ino:row.published,mode:0o40755},{ino:BigInt(row.actual),mode:0o40755,dev:1n},1n)).toBe(oracle);}}finally{db.close();}
});
