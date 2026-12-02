import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import ts from "typescript";
import {resolve} from "node:path";
import fixture from "./🔣️.json" with {type:"json"};

test("lazy puzzle uses an issued contained producer and retained wasm reader",()=>{
 const path=new URL("../🟦️.ts",import.meta.url),source=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true),calls:string[]=[];const visit=(node:ts.Node)=>{if(ts.isCallExpression(node))calls.push(node.expression.getText(source));ts.forEachChild(node,visit);};visit(source);
 for(const name of ["withContainedScriptInvocationV1","withHandledScriptInvocationSignalV1","withRepositoryWasmPackageV1","withLazyProducerServiceV1"])expect(calls).toContain(name);expect(source.text).toContain("withCheckedWasmPackageFileV1,async channel");
 const db=new Database(":memory:");try{expect((db.query("select json_extract(?, '$.producer') value").get(JSON.stringify(fixture)) as {value:string}).value).toBe("WasmScript");}finally{db.close();}
});

test("lazy puzzle owner links its actual imports",async()=>{expect(typeof (await import("../🟦️.ts")).withLazyPuzzleProducerV1).toBe("function");});

test("root gates lazy Puzzle on its missing play publication and forwards the issued channel",()=>{
 const root=readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8");expect(root).toContain('request.variant === "s" && facet === "play"');expect(root).toContain("deferPuzzle");expect(root).toContain("delivery.id === \"puzzle\"");expect(root).toContain("withLazyPuzzleProducerV1");expect(root).toContain("runWithLazyPuzzle");
});

test("serve links the branded channel and preserves its ordinary facet otherwise",async()=>{
 const path=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts"),source=readFileSync(path,"utf8");expect(source).toContain("requireLazyPuzzleChannelV1(channel, this.invocation)");expect(source).toContain('engines:lazyPuzzle?"renderer":facet');expect(source).toContain("...(lazyPuzzle?[lazyPuzzle]:[])");expect(typeof (await import(path)).ServeScript.prototype.runWithLazyPuzzle).toBe("function");
});
