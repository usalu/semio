import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";

const [indexName, indexDigest, donorName, donorDigest, outputName, ...ancestorNames] = Bun.argv.slice(2);
const safeName = name => typeof name === "string" && /^[a-z0-9][a-z0-9._-]*$/i.test(name);
const safeDigest = digest => typeof digest === "string" && /^[a-f0-9]{64}$/.test(digest);
if (![indexName, donorName, outputName, ...ancestorNames].every(safeName) || ![indexDigest, donorDigest].every(safeDigest)) {
    throw Error("Provide verified index name/hash, donor name/hash and new output name, optionally with exact ancestor stage names");
}

const generated = path.join(import.meta.dir, "🗑️generated");
const hash = data => createHash("sha256").update(data).digest("hex");
function verified(file, digest) {
    if (!safeDigest(digest)) throw Error("Invalid object digest");
    const bytes = fs.readFileSync(file);
    if (hash(bytes) !== digest) throw Error("Changed object " + file);
    return bytes;
}
function manifests(stage, name, digest) {
    return JSON.parse(verified(path.join(stage, name), digest));
}

function patchHunks(beforeFile, afterFile) {
    const diff = Bun.spawnSync(["git", "-c", "core.quotepath=false", "diff", "--no-index",
        "--no-ext-diff", "--no-textconv", "--no-color", "--unified=3", "--", beforeFile, afterFile]);
    if (diff.exitCode !== 1) throw Error("Donor files need a nonempty textual diff: " + diff.stderr.toString());
    const hunks = [];
    let current;
    for (const line of diff.stdout.toString().split("\n")) {
        if (line.startsWith("@@ ")) {
            current = [];
            hunks.push(current);
        } else if (current && line !== "") {
            if (!/^[-+ ]/.test(line)) throw Error("Donor hunk contains unsupported line metadata");
            current.push(line);
        }
    }
    if (!hunks.length) throw Error("Donor diff has no line hunks");
    return hunks.map(lines => [
        lines.filter(line => line[0] !== "+").map(line => line.slice(1)).join("\n") + "\n",
        lines.filter(line => line[0] !== "-").map(line => line.slice(1)).join("\n") + "\n",
    ]);
}

function applyExact(text, hunks, source) {
    for (const [before, after] of hunks) {
        const first = text.indexOf(before);
        if (first < 0 || text.indexOf(before, first + 1) >= 0) throw Error("Missing or repeated exact hunk in " + source);
        text = text.slice(0, first) + after + text.slice(first + before.length);
    }
    return text;
}

const index = manifests(generated, indexName, indexDigest);
const [parentName, parentDigest] = index.parent;
const parent = path.join(generated, parentName);
const objects = (stage, digest) => path.join(stage, "objects", digest);
const source = new Map();
for (const [relative, live, digest] of manifests(parent, "inventory.json", parentDigest)) {
    source.set(relative, { live, digest, stage: parent });
}
const chainDirs = [parent, ...ancestorNames.map(name => path.join(generated, name))];
for (const [name, manifestDigest] of index.deltas) {
    const stage = path.join(generated, name);
    const supplemental = path.join(stage, "preimages.json");
    if (fs.existsSync(supplemental)) {
        for (const [relative, digest] of JSON.parse(fs.readFileSync(supplemental))) {
            if (source.has(relative)) throw Error("Duplicate source pin " + relative);
            verified(objects(stage, digest), digest);
            source.set(relative, { live: digest, digest, stage });
        }
    }
    for (const [relative, live, previousDigest, digest] of manifests(stage, "updates.json", manifestDigest)) {
        const previous = source.get(relative);
        if (previous ? previous.live !== live || previous.digest !== previousDigest : live !== null || previousDigest !== null) {
            throw Error("Index predecessor mismatch at " + relative);
        }
        source.set(relative, { live, digest, stage });
    }
    chainDirs.push(stage);
}

const donor = path.join(generated, donorName);
if (fs.existsSync(path.join(donor, "preimages.json"))) throw Error("Apply donor supplemental pins through the source verifier first");
const staged = [];
const seen = new Set();
const rustfmt = Bun.which("rustfmt") ?? path.join(process.env.CARGO_HOME ?? path.join(require("node:os").homedir(), ".cargo"), "bin", process.platform === "win32" ? "rustfmt.exe" : "rustfmt");
for (const [relative, live, previousDigest, nextDigest] of manifests(donor, "updates.json", donorDigest)) {
    if (typeof relative !== "string" || !relative.endsWith(".rs") || relative.split("/").includes("..")
        || path.isAbsolute(relative) || [...relative].length > 256 || seen.has(relative)) {
        throw Error("Unsupported or duplicate Rust source path " + relative);
    }
    seen.add(relative);
    const previous = source.get(relative);
    if (previous ? previous.live !== live : live !== null || previousDigest !== null || fs.existsSync(relative)) {
        throw Error("Live base mismatch at " + relative);
    }
    const donorFile = objects(donor, nextDigest);
    let next = verified(donorFile, nextDigest);
    const current = previous && verified(objects(previous.stage, previous.digest), previous.digest);
    if (previous && previous.digest !== previousDigest) {
        if (!safeDigest(previousDigest)) throw Error("Invalid donor ancestor");
        const donorBaseFile = [...chainDirs, donor].map(stage => objects(stage, previousDigest)).find(file => fs.existsSync(file));
        if (!donorBaseFile) throw Error("Missing donor ancestor " + previousDigest);
        const donorText = verified(donorBaseFile, previousDigest).toString();
        const hunks = patchHunks(donorBaseFile, donorFile);
        if (applyExact(donorText, hunks, relative) !== next.toString()) throw Error("Donor round-trip differs at " + relative);
        next = Buffer.from(applyExact(current.toString(), hunks, relative));
    }
    const parse = Bun.spawnSync([rustfmt, "--edition", "2024", "--emit", "stdout", "--config", "skip_children=true"], { stdin: next });
    if (parse.exitCode !== 0) throw Error(relative + "\n" + parse.stderr.toString());
    const after = hash(next);
    if (after === previous?.digest) throw Error("Donor already applied at " + relative);
    staged.push({ next, row: [relative, live, previous?.digest ?? null, after] });
}

const output = path.join(generated, outputName);
fs.mkdirSync(output);
fs.mkdirSync(path.join(output, "objects"));
for (const { next, row } of staged) {
    if (!fs.existsSync(objects(output, row[3]))) fs.writeFileSync(objects(output, row[3]), next, { flag: "wx" });
}
const receipt = JSON.stringify(staged.map(({ row }) => row)) + "\n";
fs.writeFileSync(path.join(output, "updates.json"), receipt, { flag: "wx" });
console.log(JSON.stringify({ staged: staged.length, digest: hash(receipt) }));
