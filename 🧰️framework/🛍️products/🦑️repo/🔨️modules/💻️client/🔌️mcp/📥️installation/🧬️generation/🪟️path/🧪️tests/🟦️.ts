import {expect, test} from "bun:test";
import {win32} from "node:path";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};

const valid=new Ajv({strict:false}).compile({definitions:schema.definitions,$ref:"#/definitions/PathCase"});
const windowsSpelling=(value:string)=>value.replaceAll("/","\\").replace(/\\+$/u,"")
    .replace(/^\\\\\?\\UNC\\/iu,"\\\\").replace(/^\\\\\?\\(?=[A-Za-z]:)/u,"");
const identity=(value:string)=>windowsSpelling(value).toLowerCase();
function independentPath(before:string|null,root:string,directory:string):string {
    const desired=identity(directory);
    const keep=(component:string)=>{
        const canonical=windowsSpelling(component);
        return identity(canonical)!==desired
            && !(identity(win32.dirname(canonical))===identity(root)&&/^[a-f0-9]{64}$/u.test(win32.basename(canonical)));
    };
    return [windowsSpelling(directory),...(before?before.split(";").filter(keep):[])].join(";");
}

for(const row of fixture)test(row.name,()=>{
    expect(valid(row)).toBe(true);
    expect(independentPath(row.before,row.root,row.directory)).toBe(row.after);
    expect(independentPath(row.after,row.root,row.directory)).toBe(row.after);
});

test("Windows installation opts into native persistence and probes on its new process PATH",async()=>{
    const source=await Bun.file(new URL("../../../🟦️.ts",import.meta.url)).text();
    const ts=await import("typescript");
    const tree=ts.createSourceFile("install.ts",source,ts.ScriptTarget.ESNext,true);
    const statement=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==="InstallScript");
    expect(statement).toBeDefined();
    const code=ts.transpileModule(statement!.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
    const directory=String.raw`C:\Users\dev\AppData\Local\Semio\repo\bin`;
    const binary=String.raw`C:\workspace\repo.exe`;
    const original={};
    const control={signal:new AbortController().signal};
    const digest="a".repeat(64),receipt="b".repeat(64);
    const calls:unknown[]=[];
    const env={Path:String.raw`C:\Windows`,LOCALAPPDATA:String.raw`C:\Users\dev\AppData\Local`};
    const probe=async(program:string,_root:string,environment:unknown,invocation:unknown,phase:unknown)=>{
        expect(invocation).toBe(original);expect(phase).toBe(control);
        calls.push(["probe",program,environment]);
    };
    const plan={
        platform:"win32",home:String.raw`C:\Users\dev`,directory,
        executable:directory+"\\repo.exe",root:win32.dirname(directory),
    };
    const ports={
        BundleScript:class{},
        process:{platform:"win32",env},
        generationPolicy:{publishFlag:"--native-publish",userPathFlag:"--user-path"},
        installationPolicy:{nativeProbe:["--language=en","replica","--help"]},
        createIssuedResourceControlV1:()=>control,
        requireIssuedResourceControlInvocationV1:()=>{},
        checkResourceLeaseControl:()=>{},
        checkScriptInvocation:()=>{},
        nativeRepoPublicationV1:()=>({binary,mode:"release"}),
        scriptInvocationBudget:()=>500,
        compilerAdmissionBudgetV1:()=>500,
        scriptResourceProcessEnvironmentV1:(_phase:unknown,environment:unknown)=>environment,
        scriptInvocationEnvironment:(_owner:unknown,environment:unknown)=>environment,
        repositoryLeaseDirectoryV1:()=>"/fixture/leases",
        nativeRepoInstallationPlanV1:()=>plan,
        nativeRepoActiveFrontendV1:()=>({generation:"g",frontend:digest,path:binary}),
        homedir:()=>plan.home,
        probeNativeRepoToolDispatchV1:probe,
        runOwnedCommand:async(program:string,args:string[],_workspace:string,_label:string,_budget:number,options:{env:unknown})=>calls.push([program,args,options.env]),
        withNativeRepoInstallationArtifactV1:async(_options:unknown,admit:(digest:string)=>Promise<unknown>,publish:(digest:string,receipt:string)=>Promise<void>)=>{
            const result=await admit(digest);
            await publish(digest,receipt);
            return result;
        },
        console:{log:()=>{}},
    };
    const InstallScript=new Function(...Object.keys(ports),code+";return InstallScript;")(...Object.values(ports));
    await Object.assign(new InstallScript(),{invocation:original,repoRoot:String.raw`C:\workspace`}).run([]);
    const current={...env,Path:directory+";"+env.Path};
    expect(calls).toEqual([
        [binary,["--help"],env],["probe",binary,env],[binary,["--language=en","replica","--help"],env],
        [binary,["--native-publish",digest,"release",receipt,"--user-path"],env],
        ["repo",["--help"],current],["probe","repo",current],
    ]);
});
