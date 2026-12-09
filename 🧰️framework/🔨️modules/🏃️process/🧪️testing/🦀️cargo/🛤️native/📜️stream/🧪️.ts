import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import fixture from "./🔣️.json" with {type:"json"};
import {CargoHostStreamV1} from "./🟦️.ts";

test("stream projects the same artifact and diagnostic as an independent JSON parser",()=>{
 const oracle=spawnSync("python3",["-c",'import json,sys; x=json.load(sys.stdin); a=[v["executable"] for v in x["lines"] if v.get("reason")=="compiler-artifact" and v.get("manifest_path")=="/source/Cargo.toml" and v.get("target",{}).get("name")=="host" and "bin" in v["target"].get("kind",[]) and isinstance(v.get("executable"),str)]; print(json.dumps({"executable":a[-1],"diagnostics":"".join(v.get("message",{}).get("rendered","") for v in x["lines"] if v.get("reason")=="compiler-message")}))'],{input:JSON.stringify(fixture),encoding:"utf8"});
 expect(oracle.status).toBe(0);expect(JSON.parse(oracle.stdout)).toEqual(fixture.expected);
 const stream=new CargoHostStreamV1(1024,"/source/Cargo.toml");const bytes=Buffer.from(fixture.lines.map(x=>JSON.stringify(x)).join("\n")+"\n");for(const byte of bytes)stream.stdout(Buffer.from([byte]));
 expect(stream.executable()).toBe(fixture.expected.executable);expect(stream.diagnostics()).toBe(fixture.expected.diagnostics);
});

test("oversized records and diagnostics remain bounded and report truncation",()=>{
 const stream=new CargoHostStreamV1(128,"/source/Cargo.toml");stream.stdout(Buffer.from("x".repeat(4096)+"\n"));stream.stderr(Buffer.from("e".repeat(4096)));expect(stream.diagnostics()).toContain("truncated");expect(Buffer.byteLength(stream.diagnostics())).toBeLessThan(256);
});

test("split control records are delivered after oversized lines",()=>{
 const records:unknown[]=[];const stream=new CargoHostStreamV1(512,"/source/Cargo.toml",value=>{records.push(value);return true;});
 stream.stdout(Buffer.from("x".repeat(500)+"\n{\"reason\":\"semio-cargo-"));stream.stdout(Buffer.from("held\",\"status\":3}\n"));
 expect(records).toEqual([{reason:"semio-cargo-held",status:3}]);expect(stream.diagnostics()).toContain("truncated");
});
