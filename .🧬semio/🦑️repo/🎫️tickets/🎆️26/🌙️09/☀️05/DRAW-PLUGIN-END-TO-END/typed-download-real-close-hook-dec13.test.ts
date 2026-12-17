import {expect,test} from "bun:test";import {close} from "./close.ts";
test("paid close confirms exact original port",async()=>{const p={},seen:unknown[]=[];await close(async()=>{},p,x=>seen.push(x));expect(seen).toEqual([p]);});
test("failed paid close cannot confirm or discard custody",async()=>{const seen:unknown[]=[];await expect(close(async()=>{throw Error("blocked")},{},x=>seen.push(x))).rejects.toThrow("blocked");expect(seen).toEqual([]);});
