import {expect, test} from "bun:test";
import {Database} from "bun:sqlite";
import {EventEmitter} from "node:events";
import {PassThrough} from "node:stream";
import {readFileSync} from "node:fs";
import ts from "typescript";
import cases from "./accepted-census.json";

test.each(cases)("$case", async row => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const names=["requireAcceptedNativeSelectedCleanupV1","captureAcceptedNativeImageCleanupCommandV1"],nodes=source.statements.filter(node=>ts.isFunctionDeclaration(node)&&names.includes(node.name?.text??""));expect(nodes).toHaveLength(2);
 const js=ts.transpileModule(nodes.map(node=>node.getText(source).replace(/^export /u,"")).join("\n")+";return requireAcceptedNativeSelectedCleanupV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const fingerprint={dev:1n,ino:2n,mode:3n,size:4n,nlink:1n,mtimeNs:5n,ctimeNs:6n},identity={dev:1,ino:2,size:4,mode:3};
 const entry=Object.freeze({path:"/child/stage.json",type:"REG",identity,fingerprint}),roster=Object.freeze([entry]),scope={staged:{},selectedRoster:roster,mapping:"inactive",pending:new Set(),outstanding:undefined,options:{cleanup:{},creatorControl:Object.freeze({closed:true})},directory:"/child",commands:0,deactivations:0,failures:[]},commands=new WeakMap(),events:string[]=[];
 let statCalls=0;const stat=()=>({...fingerprint,mtimeNs:row.fault==="changed"||row.fault==="changed-after"&&++statCalls>=4?99n:5n,isSymbolicLink:()=>false,isFile:()=>true,isDirectory:()=>false});
 const ports={check:(_scope:unknown,cleanup:boolean)=>{expect(cleanup).toBe(true);events.push("cleanup-check");},nativeSelectedDescriptorProtocolV1:()=>({maximumExactFileGuards:5,maximumBytes:1024,maximumLines:20}),limits:{maximumSelectedCensus:1,maximumOutputBytes:1024,maximumOutputLines:20,selectedDescriptorProgram:"lsof"},requireNativeFundedStageReceiptUnchangedV1:()=>{},exact:()=>{},withArtifactDescriptorV1:async(open:Function,body:Function)=>body(await open()),openDescriptor:async()=>({fd:7,stat:async()=>stat(),close:async()=>{}}),lstatSync:()=>stat(),constants:{O_RDONLY:0,O_NOFOLLOW:0,O_NONBLOCK:0},commands,requireArtifactDescriptorClosureV1:()=>{},readAcceptedPhysicalCleanupV1:()=>({cleanupSignal:new AbortController().signal}),checkAcceptedPhysicalCleanupV1:()=>1000,terminateOwnedChildTree:()=>{},nativeImageHdiutilProgramV1:"hdiutil",IMAGE_DETACH_PROTOCOL_V1:{protocol:{busyAttempts:0,busyPauseMilliseconds:0}},assertNativeSelectedDescriptorCustodyV1:(result:Record<string,unknown>,guard:Record<string,unknown>)=>{expect(result.status).toBe(0);expect(guard.files).toEqual([{fd:7,path:"/child/stage.json",type:"REG"}]);events.push("parsed");if(row.fault==="foreign")throw Error("foreign descriptor");},spawn:(program:string,args:string[])=>{expect(program).toBe("lsof");expect(args).toEqual(["-nP","+w","-F0pcfatn","-f","--","/child/stage.json"]);events.push("spawn");const child=new EventEmitter() as EventEmitter&{stdout:PassThrough;stderr:PassThrough};child.stdout=new PassThrough();child.stderr=new PassThrough();queueMicrotask(()=>{child.stdout.end("wire");child.stderr.end();child.emit("close",0,null);});return child;}};
 const run=new Function(...Object.keys(ports),js)(...Object.values(ports));using db=new Database(":memory:");
 const expected=db.query("select case when ?1='none' then 'accepted' else 'retained' end outcome").get(row.fault) as {outcome:string};expect(expected.outcome).toBe(row.outcome);
 if(row.outcome==="accepted")await run(scope);else await expect(run(scope)).rejects.toThrow();
 expect(events.includes("spawn")).toBe(row.fault!=="changed");expect(events.includes("parsed")).toBe(row.fault!=="changed");
});

test("creator freezes exact roster only after accepted body work drains", async () => {
 const source=ts.createSourceFile("command.ts",readFileSync(new URL("./🟦️.ts",import.meta.url),"utf8"),ts.ScriptTarget.Latest,true);
 const owner=source.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="stopNativeImageBodyV1");if(!owner)throw Error("Creator stop owner missing");
 const js=ts.transpileModule(owner.getText(source).replace(/^export /u,"")+";return stopNativeImageBodyV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const identity={dev:1,ino:2,mode:3,size:4},stage={path:"/child/stage.json"},created=new Map([["/child",identity],["/child/m",identity],["/child/image.json",identity]]),scope={bodyOpen:true,pending:new Set(),failures:[],staged:stage,created,directory:"/child",root:"/child/m",image:"/child/fixed.dmg",backing:identity} as Record<string,any>;
 const fp={dev:1n,ino:2n,mode:3n,size:4n,nlink:1n,mtimeNs:5n,ctimeNs:6n};
 const ports={scopeOf:()=>scope,requireNativeFundedStageReceiptUnchangedV1:()=>{},join:(...parts:string[])=>parts.join("/"),stamp:()=>identity,lstatSync:(path:string)=>{if(path==="/child/m"||path==="/child/fixed.dmg")throw Error("active mount state cannot be sampled");return fp;}};
 const stop=new Function(...Object.keys(ports),js)(...Object.values(ports));await stop({});
 expect(scope.bodyOpen).toBe(false);expect(Object.isFrozen(scope.selectedRoster)).toBe(true);expect(scope.selectedRoster.map((entry:{path:string})=>entry.path)).toEqual(["/child","/child/m","/child/fixed.dmg","/child/image.json","/child/stage.json"]);
 expect(scope.selectedRoster.every((entry:unknown)=>Object.isFrozen(entry))).toBe(true);expect(scope.selectedRoster[1].fingerprint).toBeUndefined();expect(scope.selectedRoster[2].fingerprint).toBeUndefined();
});
