import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./spatial-worker-wiring.json";
import {distributionLayoutForVariantV1,distributionChunkName} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🟦️.ts";

test("Shooting supplies its own module worker and an explicit production owner",()=>{
 expect(new Ajv().validate({type:"object",additionalProperties:false,required:["version","variant","entry","worker","server","output"],properties:{version:{const:1},variant:{const:"shooting"},entry:{type:"string"},worker:{type:"string"},server:{type:"string"},output:{type:"string"}}},fixture)).toBe(true);
 const source=readFileSync(fixture.entry,"utf8"),file=ts.createSourceFile(fixture.entry,source,ts.ScriptTarget.Latest,true),calls:ts.CallExpression[]=[];
 const walk=(n:ts.Node)=>{if(ts.isCallExpression(n))calls.push(n);ts.forEachChild(n,walk)};walk(file);
 const boot=calls.find(n=>n.expression.getText(file)==="bootFrameworkOsDev");expect(boot).toBeDefined();expect(boot!.arguments[0]!.getText(file)).toContain("exactSolidWorkerFactory");
 const entry=readFileSync(fixture.worker,"utf8");expect(entry).toContain("serveExactSolidWorker(self as unknown as Parameters<typeof serveExactSolidWorker>[0], () => new SemioGeometrySession())");expect(resolve(fixture.worker,"../"+entry.match(/from "([^"]+)"/)![1])).toBe(join(process.cwd(),fixture.server));
 for(const mode of ["prototype","release"] as const){const root=process.cwd(),products=join(root,".cache","products"),layout=distributionLayoutForVariantV1(root,products,mode,fixture.variant);expect(distributionChunkName(layout,{facadeModuleId:fixture.worker,moduleIds:[fixture.worker]})).toBe(layout.bundles+"/"+fixture.output);expect(()=>distributionChunkName(distributionLayoutForVariantV1(root,products,mode,"raster"),{facadeModuleId:fixture.worker,moduleIds:[fixture.worker]})).toThrow();}
});

test("both Vite configurations resolve managed wasm within workers",()=>{
 for(const name of ["🟦️.ts","📦️release.ts"]){const source=readFileSync(join("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite",name),"utf8"),file=ts.createSourceFile(name,source,ts.ScriptTarget.Latest,true);let worker:ts.PropertyAssignment|undefined;const visit=(n:ts.Node)=>{if(ts.isPropertyAssignment(n)&&n.name.getText(file)==="worker"&&ts.isObjectLiteralExpression(n.initializer))worker=n;ts.forEachChild(n,visit)};visit(file);expect(worker?.getText(file)).toContain("managedWasmPackagesVitePluginV1");}
});

test("the boot and host ports forward the variant factory",()=>{
 const base="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/";
 for(const name of ["🟦️.ts","🖥️renderer/🟦️.ts","🖥️renderer/⚛️react.ts","🪝️host-ports/🟦️.ts"])expect(readFileSync(join(base,name),"utf8")).toContain("exactSolidWorkerFactory");
 const host=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🪝️host-ports/🟦️.ts","utf8");expect(host).toContain("exactSolidWorkerFactory?: () => Worker");
});

test("React boot restores the worker factory on dispose and boot failure",async()=>{
 const file=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🖥️renderer/⚛️react.ts","utf8"),start=file.indexOf("export async function bootActiveRendererV1");
 const body=new Bun.Transpiler({loader:"ts"}).transformSync(file.slice(start)).replace("export async function","async function");
 const events:string[]=[],factory=()=>({} as Worker),options={exactSolidWorkerFactory:factory},input={options,rows:{},plugin:"shooting",plugins:[],appId:undefined,appRole:undefined,locks:{},defaults:{},brand:undefined,siteNavigation:undefined};let fail=false;
 const boot=new Function("configureHostPorts","bootFrameworkOs","createFrameworkOsHostPortsV1",body+";return bootActiveRendererV1;")((value:{exactSolidWorkerFactory:unknown})=>{expect(value.exactSolidWorkerFactory).toBe(factory);events.push("configure");return ()=>events.push("restore")},async()=>{events.push("boot");if(fail)throw Error("failed");return {dispose(){events.push("dispose")}}},()=>({}));
 const mounted=await boot(input);expect(events).toEqual(["configure","boot"]);mounted.dispose();mounted.dispose();expect(events).toEqual(["configure","boot","dispose","restore"]);events.length=0;fail=true;await expect(boot(input)).rejects.toThrow("failed");expect(events).toEqual(["configure","boot","restore"]);events.length=0;fail=false;const ordinary=await boot({...input,options:{}});ordinary.dispose();expect(events).toEqual(["boot","dispose"]);
});
