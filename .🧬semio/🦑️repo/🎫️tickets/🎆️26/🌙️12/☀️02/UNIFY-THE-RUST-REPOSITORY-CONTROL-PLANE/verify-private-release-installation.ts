/** 🧪 Installs the genuine canonical release twice in a private POSIX home. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,statSync,writeFileSync} from "node:fs";
import {basename,dirname,join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import {homedir} from "node:os";
import {spawn,spawnSync} from "node:child_process";
import {withReleaseInstallationInvocation} from "./with-release-installation.ts";

const [rootArg,privateParent,mode="owner",privateArg]=process.argv.slice(2);
assert(rootArg&&privateParent&&(mode==="owner"||mode==="public"),"Checkout, private proof parent and owner/public mode required");
assert(process.platform==="darwin"||process.platform==="linux","Use a private Windows user for registry execution");
const root=resolve(rootArg),owner="🧰️framework/🛍️products/🦑️repo/🔨️modules/",framework="🧰️framework/🔨️modules/";
const load=(relative:string)=>import(pathToFileURL(join(root,relative)).href);
const native=await load(owner+"💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs");
const {canonicalMcpBinV1}=await load(owner+"📚️library/📦️packages/🟦️typescript/🚨️policy/🖥️cli/🟦️.ts");
const {installNativeRepoV1}=await load(owner+"💻️client/🔌️mcp/📥️installation/🟦️.ts");
const {captureInstalledFrontendProofV1}=await load(owner+"📚️library/🧪️testing/📦️installed-frontend/🟦️.ts");
const routing=await load(framework+"🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const profiles=JSON.parse(readFileSync(join(root,owner,"💻️client/🔌️mcp/📥️installation/🧬️schema/🔣️.json"),"utf8")).$defs.Protocol.const;
const source=canonicalMcpBinV1(root,"release"),receipt=join(dirname(source),"release-source.json");
const hash=(file:string)=>createHash("sha256").update(readFileSync(file)).digest("hex");
assert(lstatSync(receipt,{throwIfNoEntry:false})?.isFile(),"Canonical release requires a physical source receipt");
const held={binaryDigest:hash(source),receiptDigest:hash(receipt)};
const witness=JSON.parse(readFileSync(receipt,"utf8"));
assert.equal(witness.binary.sha256,held.binaryDigest);
assert.equal(witness.binary.bytes,statSync(source).size);
function good(program:string,args:string[],env=process.env,timeout=45000){
    const child=spawnSync(program,args,{env,cwd:root,timeout,encoding:"utf8"});
    assert.equal(child.status,0,child.stderr+String(child.error??""));
    return child.stdout;
}
function identity(file:string){
    const stat=statSync(file,{bigint:true});
    return [stat.dev,stat.ino,stat.mtimeNs,stat.mode,hash(file)] as const;
}

if(privateArg===undefined){
    const privateRoot=mkdtempSync(join(resolve(privateParent),"pub-install-")),home=join(privateRoot,"home");
    try {
        mkdirSync(home);
        const {hostCapacityDirectoryV1}=await load(framework+"🏃️process/🏗️build/🌡️host-capacity/🎫️gate/📖️status/🟦️.ts");
        const environment={...process.env,SEMIO_HOST_CAPACITY_DIRECTORY:hostCapacityDirectoryV1(),HOME:home,USERPROFILE:home,XDG_DATA_HOME:join(privateRoot,"data"),XDG_CACHE_HOME:join(privateRoot,"cache"),
            REPO_MCP_BIN:undefined,REPO_CLI_BIN:undefined,SEMIO_BUILD_MODE:"release",SEMIO_LANGUAGE:"en",
            SEMIO_WORKSPACE_ROOT:root,SEMIO_RUNTIME_CACHE:join(root,".cache/b/t/m")};
        const child=spawnSync(process.execPath,[fileURLToPath(import.meta.url),root,resolve(privateParent),mode,privateRoot],
            {env:environment,cwd:root,...(mode==="owner"?{timeout:480000}:{}),stdio:"inherit"});
        assert.equal(child.status,0,child.error?.message??`Private installer stopped ${child.signal??child.status}`);
    } finally { rmSync(privateRoot,{recursive:true,force:true}); }
} else {
    const privateRoot=resolve(privateArg),home=join(privateRoot,"home");
    assert.equal(dirname(privateRoot),resolve(privateParent));
    assert.match(basename(privateRoot),/^pub-install-[A-Za-z0-9]{6}$/u);
    assert.equal(homedir(),home,"Private home must be present at runtime startup");
    const profile=join(home,".profile");
    const authored="# unrelated user text\n";
    writeFileSync(profile,authored,{mode:0o640,flag:"wx"});
    const layout=native.nativeRepoLayoutV1(process.platform,home,process.env.LOCALAPPDATA??"");
    const current=join(layout.root,"current.json");
    await withReleaseInstallationInvocation(root,async invocation=>{
        const control=routing.createIssuedResourceControlV1(invocation,"test:release-cold-warm-install",0);
        const install=async()=>{
            if(mode==="public"){
                const child=spawn(source,["--lang=en","run","repo-mcp:install:release"],{env:process.env,cwd:root,stdio:"inherit"});
                const status=await new Promise<number|null>((resolve,reject)=>{
                    child.once("error",reject);
                    child.once("close",resolve);
                });
                assert.equal(status,0,"Registered installation failed");

            }
            else await installNativeRepoV1({root:join(root,owner,"💻️client/🔌️mcp"),repoRoot:root,invocation,control,expectedRelease:held});
        };
        const prove=async()=>{
            assert.equal(native.verifiedNativeRepoV1({platform:process.platform,home}),layout.executable);
            const found=await captureInstalledFrontendProofV1(root,control,process.env);
            assert.equal(found.record.digest,held.binaryDigest);
            const producedReceipt=hash(receipt);
            assert.equal(found.releaseReceipt?.digest,producedReceipt);
            const currentWitness=JSON.parse(readFileSync(receipt,"utf8"));
            const {observation,plan,...inputs}=currentWitness;
            const {observation:previousObservation,plan:previousPlan,...initialInputs}=witness;
            assert.deepEqual(inputs,initialInputs);
            assert.match(observation,/^[a-f0-9]{64}$/u);
            assert.match(plan,/^[a-f0-9]{64}$/u);
            if(mode==="owner")assert.equal(producedReceipt,held.receiptDigest);
            assert.equal(found.record.source,source);
            assert.equal(found.record.backendDigest,null);
            assert.equal(good("/bin/sh",["-ec",'. "$HOME/.profile"; command -v repo'],{...process.env,PATH:"/usr/bin:/bin"}).trim(),layout.executable);
            const nonce="native-public-installation-probe";
            assert.equal(good(layout.executable,["--lang=en","tools","exec","--light","bun","--","-e","process.stdout.write(process.argv.at(-1))",nonce]),nonce);
            const active=JSON.parse(readFileSync(current,"utf8")).generation;
            assert.equal(hash(receipt),producedReceipt);
            assert.equal(hash(source),held.binaryDigest);
            assert(readFileSync(profile,"utf8").startsWith(authored));
            return {active,producedReceipt,dispatcher:identity(layout.executable),profiles:Object.fromEntries(profiles.shellProfiles.filter((name:string)=>!profiles.existingShellProfiles.includes(name))
                .map((name:string)=>[name,identity(join(home,name))]))};
        };
        await install();
        const cold=await prove();
        await install();
        const warm=await prove();
        assert.deepEqual(warm.profiles,cold.profiles);
        if(warm.producedReceipt===cold.producedReceipt)assert.deepEqual(warm,cold);
        else {
            assert.equal(mode,"public");
            assert.notEqual(warm.active,cold.active);
            assert.equal(warm.dispatcher[4],cold.dispatcher[4]);
        }
        console.log(JSON.stringify({kind:"native-release-cold-warm-pass",mode,digest:held.binaryDigest,coldReceipt:cold.producedReceipt,warmReceipt:warm.producedReceipt,coldGeneration:cold.active,warmGeneration:warm.active}));
        const benchmark=good(layout.executable,["--lang=en","bench","latency","--root",root,"--commands=help,version","--runs=7","--json","--strict"],
            {...process.env,SEMIO_REPO_BINARY:layout.executable},90000);
        console.log(benchmark.trim());
    });
}
