import { constants,lstatSync,openSync,fstatSync,closeSync,readFileSync,readSync,mkdirSync,readlinkSync,realpathSync,symlinkSync,unlinkSync } from "node:fs";
import { basename,dirname,isAbsolute,join,relative,resolve } from "node:path";

const declarations=new URL("../📦️workspaces/🧬️schema/🔣️.json",import.meta.url);
const defs=JSON.parse(readFileSync(declarations,"utf8")).$defs, policy=defs.Protocol.const;
const pathPattern=new RegExp(defs.WorkspacePath.pattern,"u");
const namePattern=new RegExp(policy.packageNamePattern,"u"), reserved=new RegExp(policy.reservedNamePattern,"u");
const checked=path=>{if(path.length>policy.maximumPathLength)throw Error("Workspace bootstrap path exceeds its bound");return path;};
const fold=path=>process.platform==="win32"?path.toLowerCase():path;
const equal=(left,right)=>fold(left)===fold(right);

function document(path,maximum=policy.maximumManifestBytes) {
    const seen=lstatSync(checked(path));
    if (!seen.isFile() || seen.size<2 || seen.size>maximum) throw Error("Bounded physical workspace manifest required: "+path);
    const fd=openSync(path,constants.O_RDONLY|(constants.O_NOFOLLOW??0));
    try {
        const identity=facts=>[facts.dev,facts.ino,facts.size,facts.mtimeMs,facts.ctimeMs].join(":");
        const initial=identity(seen);
        if (identity(fstatSync(fd))!==initial) throw Error("Workspace manifest identity changed");
        const bytes=Buffer.alloc(seen.size);
        for (let offset=0;offset<bytes.length;) {
            const count=readSync(fd,bytes,offset,bytes.length-offset,offset);
            if (!count) throw Error("Workspace manifest shortened during bootstrap");
            offset+=count;
        }
        if (identity(fstatSync(fd))!==initial || identity(lstatSync(path))!==initial) throw Error("Workspace manifest changed during bootstrap");
        return JSON.parse(bytes.toString("utf8"));
    } finally { closeSync(fd); }
}

function ownedDirectory(path, root) {
    const value=realpathSync(checked(path)), distance=relative(root,value);
    if (isAbsolute(distance) || distance===".." || distance.startsWith("../") || distance.startsWith("..\\") || !lstatSync(value).isDirectory()) throw Error("Workspace binding escapes its checkout: "+path);
    return value;
}

function physicalDirectoryIfPresent(path) {
    const ancestors=[];
    for (let current=resolve(path);;current=dirname(current)) { ancestors.push(current); if (dirname(current)===current) break; }
    for (const current of ancestors.reverse()) {
        const facts=lstatSync(current,{throwIfNoEntry:false});
        if (!facts) return false;
        if (!facts.isDirectory() || facts.isSymbolicLink()) throw Error("Physical workspace namespace required: "+current);
    }
    return true;
}

function verifyExisting(destination,source) {
    const found=lstatSync(destination,{throwIfNoEntry:false});
    if (!found) return false;
    if (!found.isSymbolicLink() || !equal(realpathSync(destination),source)) throw Error("Foreign workspace package binding: "+destination);
    return true;
}

/** 🔗️ Prepares local source links before the managed bootstrap resolves its build dependencies; a managed link into the dependency store whose image generation is gone or is not the current generation (a reset, an unmounted or a not yet provisioned dependency image) is removed so the native stage never depends on the image it precedes. */
export function prepareBootstrapWorkspaceV1(root, check) {
    root=realpathSync(root);
    const endpoint=join(root,policy.directory);
    const endpointFacts=lstatSync(endpoint,{throwIfNoEntry:false});
    if (endpointFacts?.isSymbolicLink()) {
        const metadata=document(join(root,policy.managed.budgetPolicy)), bun=document(join(root,policy.managed.managerDirectory,"🍞️bun/🔣️.json"));
        let directory=metadata.partitions.dependencies.directory;
        const state=process.env.SEMIO_MACHINE_STATE_DIRECTORY;
        directory=state?join(state,directory.replace(/^\.cache\//,"")):join(root,directory);
        const store=join(directory,"m"), namespace=join(store,bun.generationDirectory), targetText=readlinkSync(endpoint), link=resolve(dirname(endpoint),targetText);
        const requireEndpoint=()=>{const current=lstatSync(endpoint);if(!current.isSymbolicLink()||current.dev!==endpointFacts.dev||current.ino!==endpointFacts.ino||current.mtimeMs!==endpointFacts.mtimeMs||readlinkSync(endpoint)!==targetText)throw Error("Workspace namespace changed during bootstrap");};
        const inside=(base,path)=>{ const distance=relative(base,path); return distance!=="" && !distance.startsWith("..") && !isAbsolute(distance); };
        const linkPresent=inside(store,link)?physicalDirectoryIfPresent(link):undefined;
        const vanished=!inside(store,link) && (inside(join(root,".cache"),link) || state && inside(state,link)) && physicalDirectoryIfPresent(link)===false;
        if (inside(store,link) && (!linkPresent || !inside(namespace,link)) || vanished) { requireEndpoint(); unlinkSync(endpoint); }
        else {
            const present=physicalDirectoryIfPresent(namespace), checkoutNamespace=join(root,metadata.partitions.dependencies.directory,"m",bun.generationDirectory);
            const allowed=present?namespace:checkoutNamespace;
            if (!physicalDirectoryIfPresent(allowed) || !physicalDirectoryIfPresent(link)) throw Error("Foreign managed workspace namespace");
            const target=realpathSync(endpoint), generation=dirname(target), store=realpathSync(allowed);
            if (!equal(target,link) || !equal(dirname(generation),store) || basename(target)!==policy.directory || !/^[a-f0-9]{20}$/.test(basename(generation))) throw Error("Foreign managed workspace namespace");
            requireEndpoint();
            return;
        }
    }
    const workspaces=document(join(root,"package.json")).workspaces;
    if (!Array.isArray(workspaces) || workspaces.length>policy.maximumWorkspaces) throw Error("Bounded workspace roster required");
    const names=new Set(), sources=new Set(), plan=[];
    for (const workspace of workspaces) {
        check();
        if (typeof workspace!=="string" || !pathPattern.test(workspace) || reserved.test(workspace) || sources.has(workspace.toLowerCase())) throw Error("Portable unique workspace path required");
        sources.add(workspace.toLowerCase());
        const source=ownedDirectory(join(root,workspace),root), name=document(join(source,"package.json")).name;
        if (typeof name!=="string" || !namePattern.test(name) || reserved.test(name) || names.has(name.toLowerCase())) throw Error("Portable unique workspace name required");
        names.add(name.toLowerCase());
        const destination=checked(join(endpoint,name));
        verifyExisting(destination,source);
        plan.push({source,destination});
    }
    if (!plan.length) return;
    mkdirSync(endpoint,{recursive:true});
    if (!equal(ownedDirectory(endpoint,root),endpoint)) throw Error("Physical local workspace namespace required");
    for (const {source,destination} of plan) {
        check();
        const parent=dirname(destination);
        mkdirSync(parent,{recursive:true});
        if (!equal(ownedDirectory(parent,root),parent)) throw Error("Physical workspace binding parent required");
        if (verifyExisting(destination,source)) continue;
        try { symlinkSync(source,destination,process.platform==="win32"?"junction":"dir"); }
        catch (error) { if (error.code!=="EEXIST" || !verifyExisting(destination,source)) throw error; }
    }
}
