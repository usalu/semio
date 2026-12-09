import { createHash } from "node:crypto";
import { constants, lstatSync, readSync, fstatSync, openSync, closeSync, mkdirSync, mkdtempSync, renameSync, writeFileSync, rmSync } from "node:fs";
import { join, isAbsolute } from "node:path";
import { homedir } from "node:os";
import { bunArchiveExecutable } from "../🗃️archive/🟨️.mjs";
import { machinePathV1 } from "../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import { nativeRepoDigestV1 } from "../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";

const digest = value => createHash("sha256").update(value).digest("hex");
const validDigest = value => typeof value === "string" && /^[a-f0-9]{64}$/.test(value);

/** 📏️ Reads one bounded physical bootstrap authority without accepting a replacement during the read. */
export function readBootstrapFileV1(path, maximum, check) {
    const before=lstatSync(path,{throwIfNoEntry:false});
    if (!before?.isFile() || before.size<1 || before.size>maximum) return;
    const identity=facts=>[facts.dev,facts.ino,facts.size,facts.mtimeMs,facts.ctimeMs].join(":");
    const expected=identity(before), fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
    try {
        if (identity(fstatSync(fd))!==expected) return;
        const bytes=Buffer.alloc(before.size);
        for (let offset=0;offset<bytes.length;) {
            check();
            const count=readSync(fd,bytes,offset,Math.min(1<<20,bytes.length-offset),offset);
            if (!count) return;
            offset+=count;
        }
        return identity(fstatSync(fd))===expected && identity(lstatSync(path))===expected ? bytes : undefined;
    } finally { closeSync(fd); }
}

function runtimeRoot(registry) {
    const home=homedir();
    const cache=process.platform==="win32"?process.env.LOCALAPPDATA:process.platform==="darwin"?join(home,"Library/Caches"):process.env.XDG_CACHE_HOME||join(home,".cache");
    const root=process.env[registry.cache.environment]||(cache&&join(cache,...registry.cache.user));
    if (!root || !isAbsolute(root)) throw Error("Absolute runtime store required");
    return root;
}

function ready(directory, executable, row, check) {
    const path=join(directory,executable), receipt=join(directory,".toolchain.json");
    const file=lstatSync(path,{throwIfNoEntry:false}), facts=lstatSync(receipt,{throwIfNoEntry:false});
    if (!file && !facts) return;
    if (!file?.isFile() || !facts?.isFile() || facts.size>8192) throw Error("Physical Bun installation receipt required");
    const bytes=readBootstrapFileV1(receipt,8192,check);
    if (!bytes) throw Error("Original Bun installation receipt required");
    const value=JSON.parse(bytes.toString("utf8"));
    if (value.archive!==row.sha256 || !validDigest(value.executable) || value.bytes!=null && value.bytes!==file.size
        || nativeRepoDigestV1(path,check,process.platform)!==value.executable) throw Error("Bun installation checksum differs from its receipt");
    return path;
}

function origin(url) {
    return url.protocol==="https:" || url.protocol==="http:" && ["localhost","127.0.0.1","[::1]"].includes(url.hostname);
}

function fleetArchive(root, row, check) {
    if (process.env.SEMIO_FLEET_FETCH==="off") return;
    let store=process.env.SEMIO_FLEET_STORE_ROOT;
    if (!store) {
        const state=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
        const file=state?join(state,"f/machine.json"):join(root,".cache/f/machine.json");
        const facts=readBootstrapFileV1(file,1<<20,check);
        if (facts) store=JSON.parse(facts.toString("utf8")).storeRoot;
    }
    if (typeof store!=="string" || !isAbsolute(store)) return;
    const file=join(store,"v1/fleet/fetch",row.sha256.slice(0,2),row.sha256);
    const bytes=readBootstrapFileV1(file,row.bytes,check);
    return bytes?.length===row.bytes && digest(bytes)===row.sha256 ? bytes : undefined;
}

async function download(url, row, signal, check) {
    const initial=url.origin;
    for (let redirects=0; redirects<7; redirects++) {
        check();
        const response=await fetch(url,{redirect:"manual",signal});
        if (response.status>=300 && response.status<400) {
            const location=response.headers.get("location");
            await response.body?.cancel();
            if (!location) throw Error("Bun release redirect missing its destination");
            url=new URL(location,url);
            if (!origin(url) || url.username || url.password || url.origin!==initial && !(url.protocol==="https:" && ["github.com","release-assets.githubusercontent.com","objects.githubusercontent.com"].includes(url.hostname))) throw Error("Bun release redirect refused");
            continue;
        }
        if (response.status!==200 || !response.body) throw Error("Pinned Bun archive unavailable");
        const chunks=[];
        let bytes=0;
        for await (const chunk of response.body) {
            check();
            bytes+=chunk.byteLength;
            if (bytes>row.bytes) throw Error("Pinned Bun archive exceeded its byte count");
            chunks.push(chunk);
        }
        const archive=Buffer.concat(chunks,bytes);
        if (bytes!==row.bytes || digest(archive)!==row.sha256) throw Error("Pinned Bun archive checksum failed");
        return archive;
    }
    throw Error("Bun release redirected too many times");
}

/** 🔐️ Acquires the exact registered Bun executable before the native seed is compiled. */
export async function provisionBootstrapRuntimeV1(root, registry, signal, check, probe) {
    const name=registry.selected, runtime=registry.runtimes[name];
    if (registry.contract!==1 || name!=="bun" || !/^\d+\.\d+\.\d+$/.test(runtime?.version)) throw Error("Pinned Bun runtime registry required");
    const platform=process.platform, libc=platform==="linux"&&!process.report.getReport().header.glibcVersionRuntime?"musl":"gnu";
    const row=runtime.distributions.find(entry=>entry.platform===platform && entry.arch===process.arch && [libc,"any"].includes(entry.libc));
    if (!row || !validDigest(row.sha256) || !/^bun-[a-z0-9-]+\.zip$/.test(row.archive) || !Number.isSafeInteger(row.bytes) || row.bytes<1 || row.bytes>(256<<20)) throw Error("Exact pinned Bun distribution required");
    const executable=platform==="win32"?"bun.exe":"bun";
    const parent=join(runtimeRoot(registry),name), selected=join(parent,row.sha256);
    if (join(selected,executable).length>registry.cache.maximumPathLength) throw Error("Runtime executable exceeds its path bound");
    const tools=machinePathV1(root,...registry.cache.toolsPartition,name,row.sha256);
    for (const directory of platform==="win32"?[selected,tools]:[tools,selected]) {
        const existing=ready(directory,executable,row,check);
        if (existing) { await probe(existing,runtime.version); return {path:existing,version:runtime.version}; }
    }
    const offline=["1","true"].includes(process.env.CARGO_NET_OFFLINE);
    const base=process.env[registry.cache.mirrorEnvironment]||runtime.download.base;
    const url=new URL(base.replace(/\/$/,"")+"/"+row.archive);
    if (!origin(url) || url.username || url.password || url.search || url.hash) throw Error("Pinned Bun mirror not allowed");
    console.error(`[semio] Verifying Bun ${runtime.version} / Bun ${runtime.version} wird geprüft`);
    let archive=fleetArchive(root,row,check);
    if (!archive && offline) throw Error("Pinned Bun runtime unavailable offline");
    archive??=await download(url,row,signal,check);
    const payload=bunArchiveExecutable(archive,row.archive.slice(0,-4)+"/"+executable,runtime.download.maximumExtractedBytes);
    mkdirSync(parent,{recursive:true,mode:0o700});
    const stage=mkdtempSync(join(parent,".runtime-"));
    try {
        const candidate=join(stage,executable);
        writeFileSync(candidate,payload,{flag:"wx",mode:0o755});
        await probe(candidate,runtime.version);
        check();
        writeFileSync(join(stage,".toolchain.json"),JSON.stringify({archive:row.sha256,executable:digest(payload),bytes:payload.length})+"\n",{flag:"wx",mode:0o600});
        try { renameSync(stage,selected); } catch (error) {
            if (!ready(selected,executable,row,check)) throw error;
        }
        return {path:join(selected,executable),version:runtime.version};
    } finally { rmSync(stage,{recursive:true,force:true}); }
}
