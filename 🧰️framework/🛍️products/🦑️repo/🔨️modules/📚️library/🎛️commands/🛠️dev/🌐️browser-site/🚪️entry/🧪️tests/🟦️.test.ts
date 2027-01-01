import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import ts from "typescript";
import {routeNativeBrowserSiteV1} from "../🟦️.ts";

test("site entry dispatches witnessed releases and metadata requests without losing selection",async()=>{
 const base=["repo","dev","browser-site","nest2d","release"],seen:string[]=[],candidate={path:"/held/candidate",receiptSha256:"a".repeat(64),nativeCores:[{pluginId:"neutral"}]};
 const metadata=async()=>{seen.push("metadata");},build=async()=>{seen.push("candidate");return candidate;};
 const rows=[{options:[],expected:"candidate"},{options:["--compiler-placement=repository"],expected:"candidate"},{options:["--component-source="+"b".repeat(64)],expected:"candidate"},{options:["--dependency-metadata=workspace"],expected:"metadata"},{options:["--dependency-metadata=hub","--component-source="+"b".repeat(64)],expected:"metadata"}];
 const db=new Database(":memory:");db.run("create table observed(expected text, actual text)");
 for(const row of rows){seen.length=0;const actual=await routeNativeBrowserSiteV1([...base,...row.options],metadata,build);db.run("insert into observed values (?,?)",[row.expected,seen.join()]);if(row.expected==="candidate")expect(actual).toBe(candidate);else expect(actual).toBeUndefined();}
 expect((db.query("select count(*) n from observed where expected <> actual").get() as {n:number}).n).toBe(0);db.close();
 await expect(routeNativeBrowserSiteV1([...base,"--dependency-metadata=hub"],metadata,build)).rejects.toThrow();
});

test("the live dev owner invokes the metadata and candidate modules through the route",()=>{
 const tree=ts.createSourceFile("dev.ts",readFileSync(new URL("../../../🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const calls:string[]=[];const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node))calls.push(node.getText(tree));ts.forEachChild(node,visit);};visit(tree);
 const db=new Database(":memory:");db.run("create table calls(text text)");for(const call of calls)db.run("insert into calls values (?)",[call]);
 for(const fragment of ["routeNativeBrowserSiteV1(","🌐️browser-site/🟦️.ts","🌐️browser-site/🏗️run/🟦️.ts"])expect((db.query("select count(*) n from calls where instr(text,?)>0").get(fragment) as {n:number}).n).toBeGreaterThan(0);
 db.close();
});

test("the native candidate route opens the source-capture owner", async () => {
 const route = new URL("../../🏗️run/🟦️.ts", import.meta.url);
 const module = readFileSync(route, "utf8").match(/import\("([^"]+\/🧩️driver-stages\/(?:📸️capture\/)?🟦️\.ts)"\)/u)?.[1];
 expect(module).toBeDefined();
 const owner = await import(new URL(module!, route).href);
 expect(typeof owner.captureComponentRunSourceV1).toBe("function");
});
