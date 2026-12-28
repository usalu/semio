import { createHash } from "node:crypto";
import { spawn } from "node:child_process";
import { accessSync, constants, statSync, fsyncSync, lstatSync, mkdirSync, mkdtempSync, openSync, closeSync, readFileSync, realpathSync, renameSync, rmSync, chmodSync } from "node:fs";
import { homedir } from "node:os";
import { delimiter, dirname, isAbsolute, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { checkoutLauncherVersionV1, launcherVerdictV1 } from "../🔖️current/🟦️.ts";
import { launcherSeedV1, nativeRepoDigestV1 } from "../../💻️client/🔌️mcp/📥️installation/✅️verification/🟨️.mjs";
import { validateJsonSchemaSubset } from "../../../../../🔨️modules/🧬️schema/✅️validator/🟦️.ts";
import { signStableIdentityV1 } from "../../📚️library/🏗️build/🏡️resident/🔐️consent/🔏️identity/🟨️.mjs";
import { provisionBootstrapRuntimeV1, readBootstrapFileV1 } from "./🧊️runtime.mjs";
import { prepareBootstrapWorkspaceV1 } from "./🔗️workspace.mjs";
import { publishBunShimV1 } from "../🚪️shims/🟨️.mjs";

const policy = JSON.parse(readFileSync(new URL("./🧬️schema/🔣️.json", import.meta.url), "utf8")).const;
const source = realpathSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../.."));
const windows = process.platform === "win32", suffix = windows ? ".exe" : "";
const say = (en, de) => console.error(`[semio] ${en}\n[semio] ${de}`);
const bounded = path => isAbsolute(path) && path.length <= policy.maximumPath && !/[\r\n\0]/.test(path);

/** 🧰️ Compiles just the standalone native seed before the managed compiler is available. */
export function bootstrapSeedArgumentsV1(seed, output) {
    return ["--edition=2024","--crate-type=bin","--crate-name","repo_seed","-Copt-level=2","-Cstrip=symbols",seed,"-o",output];
}

const authorityText = text => '"' + [...text].map(character => character === '"' ? '\\"' : character === "\\" ? "\\\\" : character < " " ? "\\u" + character.charCodeAt(0).toString(16).padStart(4, "0") : character).join("") + '"';

function authorityValue(value) {
    if (value === null || typeof value === "boolean") return String(value);
    if (typeof value === "number") {
        if (!Number.isSafeInteger(value) || Object.is(value, -0)) throw Error("Integer registry authority required");
        return String(value);
    }
    if (typeof value === "string") return authorityText(value);
    if (Array.isArray(value)) return "[" + value.map(authorityValue).join(",") + "]";
    if (typeof value === "object") {
        return "{" + Object.keys(value).sort((left, right) => Buffer.compare(Buffer.from(left), Buffer.from(right)))
            .map(key => authorityText(key) + ":" + authorityValue(value[key])).join(",") + "}";
    }
    throw Error("JSON registry authority required");
}

/** 🔐️ Digest of the registry slice a seed is built for (`contract`, `selected`, `runtimes`, `implementation.entries`): editing texts or policy never changes it. Same canonical form as the seed's `🤝️handoff/🔐️authority/🦀️.rs`. */
export function registryAuthorityDigestV1(registry) {
    const {contract, selected, runtimes, implementation} = registry;
    if (!implementation?.entries || contract === undefined || selected === undefined || runtimes === undefined) throw Error("Registry authority required");
    const text = "{" + [["contract", contract], ["entries", implementation.entries], ["runtimes", runtimes], ["selected", selected]]
        .map(([key, value]) => authorityText(key) + ":" + authorityValue(value)).join(",") + "}";
    return createHash("sha256").update(text).digest("hex");
}

function directory(path) {
    if (!bounded(path)) throw Error("Absolute bounded bootstrap directory required");
    mkdirSync(path, {recursive:true, mode:0o700});
    if (!lstatSync(path).isDirectory() || relative(realpathSync(path), path)) throw Error("Physical bootstrap directory required");
    return path;
}

function pinnedFile(file, maximum) {
    const facts = lstatSync(file);
    if (!facts.isFile() || facts.size <= 0 || facts.size > maximum) throw Error("Physical pinned bootstrap input required: " + file);
    return facts;
}

/** 💾️ The access a file is opened with to flush it: Windows refuses to flush a handle without write access (EPERM), other platforms flush a read-only descriptor. */
export function publicationAccessV1(platform) {
    return platform === "win32" ? constants.O_RDWR : constants.O_RDONLY;
}

function publication(file) {
    const descriptor = openSync(file, publicationAccessV1(process.platform));
    try { fsyncSync(descriptor); } finally { closeSync(descriptor); }
}

/** 📍️ Checks whether atomic rename may publish a seed over this installation entry: it never replaces a native command or another installer's file, only a launcher seed. */
export function replaceableBootstrapExecutableV1(file) {
    const existing = lstatSync(file, {throwIfNoEntry:false});
    if (!existing) return true;
    if (existing.isFile()) return launcherSeedV1(file, process.platform);
    if (!existing.isSymbolicLink()) return false;
    try {
        const target = realpathSync(file);
        const inside = relative(dirname(file), target);
        return inside !== "" && inside !== ".." && !inside.startsWith(".."+sep) && !isAbsolute(inside) && statSync(target).isFile();
    } catch (error) {
        if (["ENOENT","ENOTDIR","ELOOP"].includes(error.code)) return false;
        throw error;
    }
}

/** 🧷️ Keeps an already identical physical seed at its existing path. */
export function sameBootstrapExecutableV1(file,digest,check) {
    if (!lstatSync(file,{throwIfNoEntry:false})?.isFile()) return false;
    try { return nativeRepoDigestV1(file,check,process.platform)===digest; }
    catch { check(); return false; }
}

/** 🚪️ Publishes the managed `bun` entry next to the command and says in both languages what happened, a foreign `bun` there stays as it is. */
export function publishRuntimeEntryV1(destination, report = say) {
    const answer = publishBunShimV1(destination);
    for (const name of answer.published) report(`Pinned bun entry prepared at ${join(destination, name)}`, `Eintrittspunkt für das gepinnte bun liegt unter ${join(destination, name)}`);
    for (const name of answer.refused) report(`${join(destination, name)} is not the managed bun entry and stays as it is; a plain bun there is not the pinned one`, `${join(destination, name)} ist nicht der verwaltete bun-Eintrittspunkt und bleibt unverändert; ein einfaches bun dort ist nicht das gepinnte`);
    return answer;
}

/** 🦀️ Locates the provisioned rustup executable for the exact dated toolchain lookup. */
export function bootstrapRustupV1(cargoHome, searchPath) {
    const binary = "rustup" + suffix;
    const directories = searchPath.split(delimiter).map(entry => windows ? entry.replace(/^"(.*)"$/u, "$1") : entry);
    for (const directory of [join(cargoHome, "bin"), ...directories]) {
        if (!isAbsolute(directory)) continue;
        const candidate = join(directory, binary);
        if (!bounded(candidate)) continue;
        try {
            if (!statSync(candidate).isFile()) continue;
            accessSync(candidate, constants.X_OK);
            return candidate;
        } catch (error) {
            if (!["ENOENT", "ENOTDIR", "EACCES", "EPERM"].includes(error.code)) throw error;
        }
    }
    throw Error("Provisioned rustup executable required / Eingerichtetes rustup-Programm erforderlich");
}

/** 🛫️ The outcome name of an exit status of `repo prelaunch`; any status the schema does not declare means the check could not run. */
export function prelaunchOutcomeV1(status) {
    return Object.entries(policy.prelaunch.exitCodes).find(([, code]) => code === status)?.[0] ?? "unavailable";
}

const prelaunchText = (key, values = {}) => {
    const row = policy.prelaunch.texts[key];
    const fill = text => Object.entries(values).reduce((out, [name, value]) => out.replaceAll(`{${name}}`, String(value)), text);
    return [fill(row.en), fill(row.de)];
};

const prelaunchHost = {
    exists: file => { try { return statSync(file).isFile(); } catch { return false; } },
    status: (binary, args, signal) => new Promise(accept => {
        const handle = spawn(binary, args, {stdio:"inherit", windowsHide:true});
        const stop = () => handle.kill();
        signal?.addEventListener("abort", stop, {once:true});
        handle.on("error", () => accept(null));
        handle.on("close", code => { signal?.removeEventListener("abort", stop); accept(code); });
    })
};

/** 🛫️ Runs an already installed `repo prelaunch` over the closure that is about to be built; never a silent pass: an absent, older or failing check is reported as unavailable and only `broken` and `cancelled` stop the installation. */
export async function prelaunchV1(executable, signal, host = prelaunchHost, report = say) {
    const {verb, projects} = policy.prelaunch;
    if (!host.exists(executable)) { report(...prelaunchText("absent", {path: executable})); return "unavailable"; }
    const probe = await host.status(executable, [verb], signal);
    if (probe !== policy.prelaunch.exitCodes.unavailable) { report(...prelaunchText("stale", {path: executable})); return "unavailable"; }
    const status = await host.status(executable, [verb, ...projects], signal);
    const outcome = prelaunchOutcomeV1(status);
    if (outcome === "unavailable") report(...prelaunchText("failed", {status}));
    else report(...prelaunchText(outcome));
    return outcome;
}

async function install(destination) {
    if (!["darwin","linux","win32"].includes(process.platform)) throw Error("Qualified native platform required");
    destination = directory(resolve(destination));
    const executable = join(destination, policy.binary + suffix);
    if (!bounded(executable) || !bounded(join(destination, ".repo-stage-000000", policy.binary + suffix))) throw Error("Bootstrap executable exceeds the path bound");
    if (!replaceableBootstrapExecutableV1(executable)) throw Error("Owned bootstrap executable required");
    const toolchain = join(source, policy.toolchain);
    pinnedFile(toolchain, 4096);
    const registryFile=join(source,policy.registry), seed=join(dirname(fileURLToPath(import.meta.url)),policy.seed);
    const registryBytes=readBootstrapFileV1(registryFile,1 << 20,()=>{});
    if (!registryBytes || relative(realpathSync(registryFile),registryFile)) throw Error("Physical pinned bootstrap registry required");
    const parse=bytes=>JSON.parse(new TextDecoder("utf-8",{fatal:true}).decode(bytes)), registry=parse(registryBytes), authority=registryAuthorityDigestV1(registry);
    const schema=JSON.parse(readFileSync(new URL("../🗂️registry/🧬️schema/🔣️.json",import.meta.url),"utf8"));
    if (validateJsonSchemaSubset(schema,registry).length) throw Error("Malformed pinned bootstrap registry");
    pinnedFile(seed,65536);
    const build=registry.implementation.entries.build;
    if (JSON.stringify(build.prefix)!=='["repo"]' || build.runtime && build.runtime!==registry.selected ||
        typeof build.script!=="string" || build.script.split("/").some(part=>!part || [".",".."].includes(part) || /[\\:\0]/.test(part))) throw Error("Exact registered build entry required");
    const entry=join(source,build.script);
    pinnedFile(entry,1 << 20);
    const workspace=registry.implementation.entries.workspace;
    if (!workspace || workspace.runtime && workspace.runtime!==registry.selected || typeof workspace.script!=="string" || workspace.script.split("/").some(part=>!part || [".",".."].includes(part) || /[\\:\0]/.test(part))) throw Error("Exact registered workspace entry required");
    const workspaceEntry=join(source,workspace.script);
    pinnedFile(workspaceEntry,1 << 20);
    const channels = [...readFileSync(toolchain, "utf8").matchAll(/^channel\s*=\s*"(nightly-\d{4}-\d{2}-\d{2})"\s*$/gm)];
    if (channels.length !== 1) throw Error("Exact dated Rust toolchain required");
    const channel = channels[0][1];
    const cargoHome = resolve(process.env.CARGO_HOME || join(homedir(), ".cargo"));
    const rustup = bootstrapRustupV1(cargoHome, process.env.PATH ?? "");
    let child, interrupted = false;
    const abort = new AbortController();
    const stop = () => {
        interrupted = true;
        abort.abort();
        if (!child?.pid) return;
        if (windows) spawn("taskkill.exe", ["/PID", String(child.pid), "/T", "/F"], {stdio:"ignore", windowsHide:true}).on("error", () => child?.kill());
        else try { process.kill(-child.pid, "SIGTERM"); } catch { child.kill(); }
    };
    const check = () => { if (interrupted) throw Error("Bootstrap cancelled / Einrichtung abgebrochen"); };
    const run = (binary, args, environment, cwd, capture = false) => new Promise((accept, reject) => {
        check();
        const handle = spawn(binary, args, {cwd, env:environment, detached:!windows, windowsHide:true, stdio:["ignore", capture ? "pipe" : "inherit", "inherit"]});
        child = handle;
        let output = "", overrun = false;
        handle.stdout?.setEncoding("utf8").on("data", chunk => {
            if (output.length + chunk.length > 4096) { overrun = true; handle.kill(); }
            else output += chunk;
        });
        handle.on("error", reject);
        handle.on("close", code => {
            child = undefined;
            if (interrupted || code !== 0 || overrun) reject(Error(`${binary} exited with status ${code}`));
            else accept(output.trim());
        });
    });
    const env = {...process.env, RUSTUP_AUTO_INSTALL:"0"};
    delete env.RUSTUP_TOOLCHAIN;
    delete env.RUSTUP_FORCE_UPDATE;
    process.on("SIGINT", stop);
    process.on("SIGTERM", stop);
    let stage;
    try {
        const tool = async name => {
            const file = await run(rustup, ["which", "--toolchain", channel, name], env, destination, true);
            if (!bounded(file)) throw Error("Exact pinned compiler executable required");
            pinnedFile(file, 512 << 20);
            return file;
        };
        const rustc=await tool("rustc");
        const {path:runtime,version}=await provisionBootstrapRuntimeV1(source,registry,abort.signal,check,async(binary,expected)=>{
            if (await run(binary,["--version"],env,destination,true)!==expected) throw Error("Pinned Bun version probe failed");
        });
        prepareBootstrapWorkspaceV1(source,check);
        const gate = await prelaunchV1(executable, abort.signal);
        if (gate === "broken") throw Error(prelaunchText("broken").join(" / "));
        if (gate === "cancelled") { interrupted = true; throw Error(prelaunchText("cancelled").join(" / ")); }
        say(`Building the native seed with ${channel}…`, `Nativer Starter wird mit ${channel} gebaut…`);
        const launcherVersion=checkoutLauncherVersionV1(source);
        stage = mkdtempSync(join(destination, ".repo-stage-"));
        const candidate = join(stage, policy.binary + suffix);
        await run(rustc,bootstrapSeedArgumentsV1(seed,candidate),{...env,SEMIO_SEED_ROOT:source,SEMIO_SEED_RUNTIME:runtime,SEMIO_SEED_LAUNCHER_VERSION:launcherVersion,SEMIO_SEED_BUILD:entry,SEMIO_SEED_WORKSPACE:workspaceEntry,SEMIO_SEED_REGISTRY:policy.registry,SEMIO_SEED_AUTHORITY_SHA256:authority},destination);
        chmodSync(candidate, 0o755);
        const signed=await signStableIdentityV1(candidate);
        if (signed.state==="failed") say(`The seed keeps its code-hash identity (${signed.reason}); macOS asks for the file access again after a rebuild`, `Der Starter behält seine Code-Hash-Identität (${signed.reason}); macOS fragt nach einem Neubau erneut nach dem Dateizugriff`);
        const expected=nativeRepoDigestV1(candidate,check,process.platform);
        if (await run(candidate,["--semio-seed-probe"],env,source,true)!==version || nativeRepoDigestV1(candidate,check,process.platform)!==expected) throw Error("Original native seed failed its probe");
        const reported=await run(candidate,["--version"],env,source,true), verdict=launcherVerdictV1(reported);
        if (!verdict.current || verdict.installed!==launcherVersion) throw Error(`Native seed reports launcher ${verdict.installed}, the checkout declares ${launcherVersion}`);
        publication(candidate);
        check();
        const currentRegistry=readBootstrapFileV1(registryFile,1 << 20,check);
        if (!currentRegistry || relative(realpathSync(registryFile),registryFile) || registryAuthorityDigestV1(parse(currentRegistry))!==authority) throw Error("Bootstrap registry authority changed during preparation");
        if (!replaceableBootstrapExecutableV1(executable)) throw Error("Owned bootstrap executable required");
        if (sameBootstrapExecutableV1(executable,expected,check)) {
            say(`Verified repository command already prepared at ${executable}`, `Geprüfter Repo-Befehl liegt bereits unter ${executable}`);
            publishRuntimeEntryV1(destination);
            return;
        }
        renameSync(candidate, executable);
        if (!windows) publication(destination);
        say(`Verified repository command prepared at ${executable}`, `Geprüfter Repo-Befehl liegt unter ${executable}`);
        publishRuntimeEntryV1(destination);
    } catch (error) {
        if (interrupted) process.exitCode = 130;
        throw error;
    } finally {
        if (stage !== undefined) rmSync(stage, {recursive:true, force:true});
        process.removeListener("SIGINT", stop);
        process.removeListener("SIGTERM", stop);
    }
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
    try {
        const held = JSON.parse(process.env.SEMIO_REMOTE_HELD_INSTALLERS ?? "{}").repo;
        if (held !== undefined) throw Error(held);
        const [destination, ...extra] = process.argv.slice(2);
        if (!destination || extra.length) throw Error("Exact bootstrap destination required");
        await install(destination);
    } catch (error) {
        say(`Native repository bootstrap failed: ${error.message}`, `Native Repo-Einrichtung fehlgeschlagen: ${error.message}`);
        process.exitCode ||= 1;
    }
}
