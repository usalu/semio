/** 🧪 Compares live, private CAS output and refusals from a native command with the retained implementation. */
import Ajv from "ajv";
import assert from "node:assert/strict";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,writeFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";

const [binary, mode] = process.argv.slice(2);
assert(binary && (mode === undefined || mode === "leaf"), "Pass the frozen public repo executable, or a scoped native test executable with leaf");
const workspace = process.cwd();
const casSource = resolve(process.env.SEMIO_TEST_CAS_SOURCE ?? workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas");
const {runCasCommandV1} = await import(join(casSource, "⌨️command/🟦️.ts"));
const {measureCasPartitionV1} = await import(join(casSource, "🌡️partition/🟦️.ts"));
const schema = await Bun.file(join(casSource,"📋️status/🧬️schema/🔣️.json")).json();
const fixture = await Bun.file(join(casSource,"📋️status/🧪️tests/🔣️.json")).json();
const validate = new Ajv().compile(schema);
const scratch = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "cas-live-"));
const shell = (language:string, env:NodeJS.ProcessEnv, flags:string[]) => {
    const prefix = mode === "leaf" ? ["--lang="+language] : ["--repo",workspace,"--lang",language];
    return spawnSync(resolve(binary), [...prefix,"cache","cas","status",...flags], {cwd:scratch,env:{...env,SEMIO_REPO_PROFILE:mode === "leaf" ? undefined : "1"},encoding:"utf8",timeout:4000});
};
const retained = async (language:string, environment:NodeJS.ProcessEnv, flags:string[], partition:ReturnType<typeof measureCasPartitionV1>) => {
    const lines:string[]=[];
    const context={workspace,environment,partition:()=>partition,write:(line:string)=>lines.push(line)};
    await runCasCommandV1(["status","--lang="+language,...flags],context,{signal:new AbortController().signal,progress:async()=>{}});
    return lines.join("\n");
};

try {
    for (const [language, role] of [["en","worker"],["de","cache-host"]] as const) {
        const path=join(scratch,"cas-ü-"+role);
        const environment={...process.env,SEMIO_CAS_ROOT:path,SEMIO_CAS_ROLE:role};
        mkdirSync(join(path,"v1","r"),{recursive:true});
        const census=structuredClone(fixture.census), clock=Date.now();
        census.atMs=clock;
        writeFileSync(join(path,"v1","census.json"),JSON.stringify(census));
        writeFileSync(join(path,"v1","usage.json"),JSON.stringify({version:1,atMs:clock,bytes:census.bytes}));
        writeFileSync(join(path,"v1","r","cache-host.json"),JSON.stringify({expiresAtMs:clock+60000}));
        const native=shell(language,environment,["--json","--reset","--dry-run"]);
        assert.equal(native.status,0,native.stderr+String(native.error??""));
        if (mode === "leaf") assert.equal(native.stderr,"");
        else assert(native.stderr.split("\n").some(line=>line.trimEnd().endsWith("\tcache_status::try_run")));
        const report=JSON.parse(native.stdout);
        assert(validate(report),JSON.stringify(validate.errors));
        assert.equal(report.role,role);
        const priorRole=process.env.SEMIO_CAS_ROLE;
        process.env.SEMIO_CAS_ROLE=role;
        let measured;
        try { measured=measureCasPartitionV1(path); }
        finally { if(priorRole===undefined)delete process.env.SEMIO_CAS_ROLE;else process.env.SEMIO_CAS_ROLE=priorRole; }
        assert(measured && report.partition);
        assert.equal(report.partition.partition,measured.partition);
        assert.equal(report.partition.totalBytes,measured.totalBytes);
        assert(Math.abs(report.partition.freeBytes-measured.freeBytes)<128*1024*1024,"Live available bytes changed by 128 MiB or more");
        const {usedFraction,...sample}=report.partition;
        assert.deepEqual(report,JSON.parse(await retained(language,environment,["--json"],sample)));
        const nativeText=shell(language,environment,[]);
        assert.equal(nativeText.status,0,nativeText.stderr);
        assert(nativeText.stdout.startsWith(language==="de"?"Cache-Speicher ":"Cache store "));
        assert(nativeText.stdout.includes("A {note}"));
        for(const [flag,message] of [["--unreferenced","--unreferenced belongs to gc"],["--stray","Usage / Aufruf"]]) {
            const refused=shell(language,environment,[flag]);
            assert.equal(refused.status,1,refused.stderr+String(refused.error??""));
            assert.equal(refused.stdout,"");
            assert(refused.stderr.includes(message),refused.stderr);
        }
        const {SEMIO_CAS_ROLE:_,...liveRole}=environment;
        const withReceipt=shell(language,liveRole,["--json"]);
        assert.equal(withReceipt.status,0,withReceipt.stderr);
        assert.equal(JSON.parse(withReceipt.stdout).role,"cache-host");
        writeFileSync(join(path,"v1","r","cache-host.json"),JSON.stringify({expiresAtMs:1}));
        writeFileSync(join(path,"v1","census.json"),"{broken");
        writeFileSync(join(path,"v1","usage.json"),JSON.stringify({version:1,atMs:0,bytes:50}));
        const missing=shell(language,liveRole,["--json"]);
        assert.equal(missing.status,0,missing.stderr);
        const unknown=JSON.parse(missing.stdout);
        assert.equal(unknown.role,"builder");
        assert.equal(unknown.lastCollection,null);
        assert.equal(unknown.census,null);
    }
    console.log("CAS status passed live observation, English/German text, exact JSON projection, role records and refusal checks.");
} finally { rmSync(scratch,{recursive:true,force:true}); }
