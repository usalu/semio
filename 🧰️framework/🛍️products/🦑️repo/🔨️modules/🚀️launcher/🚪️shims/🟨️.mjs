import { chmodSync, copyFileSync, lstatSync, mkdirSync, readFileSync, renameSync, rmSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const marker = "The managed bun entry";

/** 🏷️ The file names of the managed `bun` entry on a platform: the POSIX script, and the batch file on Windows. */
export function bunShimFilesV1(platform) {
    return platform === "win32" ? ["bun.cmd"] : ["bun"];
}

/** 🔎️ Whether an existing file is one of these entries (the marker text sits in its first lines), so that a newer entry may replace it and nothing else ever is. */
export function ownBunShimV1(file) {
    try {
        const facts = lstatSync(file);
        return facts.isFile() && facts.size < 16384 && readFileSync(file, "utf8").slice(0, 2048).includes(marker);
    } catch { return false; }
}

/** 🚪️ Publishes the managed `bun` entry next to the `repo` command so that a plain `bun` run in a checkout is the pinned Bun, whatever other Bun the PATH carries. An existing file that is not one of these entries (a foreign `bun`, a link to another Bun) stays untouched and is reported as refused; the answer lists what was published, kept as it was, or refused. */
export function publishBunShimV1(destination, platform = process.platform) {
    const directory = resolve(destination);
    mkdirSync(directory, { recursive: true });
    const published = [], current = [], refused = [];
    for (const name of bunShimFilesV1(platform)) {
        const target = join(directory, name), source = join(here, name);
        const existing = lstatSync(target, { throwIfNoEntry: false });
        if (existing && !ownBunShimV1(target)) { refused.push(name); continue; }
        if (existing && readFileSync(target).equals(readFileSync(source))) { current.push(name); continue; }
        const staging = join(directory, `.${name}.${process.pid}.stage`);
        try {
            copyFileSync(source, staging);
            if (platform !== "win32") chmodSync(staging, 0o755);
            renameSync(staging, target);
        } finally { rmSync(staging, { force: true }); }
        published.push(name);
    }
    return { published, current, refused };
}

if (resolve(process.argv[1] ?? "") === fileURLToPath(import.meta.url)) {
    const [destination, ...extra] = process.argv.slice(2);
    if (!destination || extra.length) { console.error("Exact shim destination required / Genaues Ziel der Shims erforderlich"); process.exitCode = 2; }
    else {
        const answer = publishBunShimV1(destination);
        console.log(JSON.stringify(answer));
        if (answer.refused.length) process.exitCode = 1;
    }
}
