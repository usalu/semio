import {statfsSync} from "node:fs";
import {resolve} from "node:path";

const root = process.cwd();
const build = resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build");
const command = ["run", "repo-cache-reset:cache-reclaim-rust"];
const {repositoryCommandKernelKeyV1, repositoryCommandKernelV1} =
    await import(build + "/⌨️command/🧭️selection/🟦️.ts");
const {readSealedPointerV1, readSealedReceiptV1, sealedEntryOfV1, sealedStoreDirectoryV1, sealedTreeDriftV1} =
    await import(build + "/🏛️sealed/🟦️.ts");
const {promoteLiveTreeV1, commitStagedLiveTreeV1, discardStagedLiveTreeV1} =
    await import(build + "/🏛️sealed/🔁️promoter/🟦️.ts");
const {promoteVerifiedV1} = await import(build + "/🏛️sealed/✅️verification/🏃️promote/🟦️.ts");

const selected = repositoryCommandKernelV1(command, process.env);
if (selected?.kind !== "task") throw Error("The authored recovery command must select the task kernel.");
const door = repositoryCommandKernelKeyV1(build + "/🏛️sealed/🚪️entry/🟦️.ts");
const kernel = repositoryCommandKernelKeyV1(selected.entry);
const store = sealedStoreDirectoryV1(root);
const pointer = (entry: string) => readSealedPointerV1(sealedEntryOfV1(root, entry));
const previous = [pointer(door), pointer(kernel)];
if (previous.some(item => item === undefined)) throw Error("The scoped promotion requires an existing sealed task group.");
const state = [door, kernel].map((entry, index) => {
    const current = previous[index]!;
    const seen = readSealedReceiptV1(sealedEntryOfV1(root, entry), current.digest);
    const matchesTree = seen?.tree ? sealedTreeDriftV1(root, seen.tree).fresh : false;
    return {entry, bytes: current.bytes, matchesTree};
});
const stageBytes = state.filter(item => !item.matchesTree).reduce((total, item) => total + item.bytes, 0);
const free = () => {
    const facts = statfsSync(store);
    return facts.bavail * facts.bsize;
};
const cushion = Math.max(...state.map(item => item.bytes));
const freeAtStart = free();
if (freeAtStart < stageBytes + cushion) throw Error("Insufficient space for the estimated new snapshots and one snapshot of reserve.");
const stop = new AbortController();
const interrupt = () => stop.abort(Error("Scoped promotion interrupted."));
const check = () => {
    if (free() < cushion) stop.abort(Error("Scoped promotion reached its disk cushion."));
    stop.signal.throwIfAborted();
};
const timer = setInterval(() => {
    try { check(); } catch {}
}, 500);
process.on("SIGINT", interrupt);
process.on("SIGTERM", interrupt);
const say = (line: string) => process.stderr.write(line);
console.log(JSON.stringify({freeAtStart, stageBytes, cushion, state, previous: previous.map(item => item!.digest)}));
try {
    process.exitCode = await promoteVerifiedV1({
        root,
        door,
        kernels: [kernel],
        argv: ["repo", ...command],
        environment: process.env,
        say,
        stage: (entry, generation) => {
            check();
            const known = state.find(item => item.entry === entry);
            if (!known || (!known.matchesTree && free() < known.bytes + cushion)) {
                throw Error("Insufficient space for the next sealed snapshot.");
            }
            return promoteLiveTreeV1(root, entry, process.env, say, stop.signal, {stage: true, generation});
        },
        commit: (entry, stage, tested) => {
            check();
            return commitStagedLiveTreeV1(root, entry, stage, process.env, say, tested);
        },
        discard: (entry, stage) => discardStagedLiveTreeV1(root, entry, stage),
    });
    console.log(JSON.stringify({free:free(), code:process.exitCode, current:[pointer(door), pointer(kernel)].map(item => item?.digest)}));
} finally {
    clearInterval(timer);
    process.off("SIGINT", interrupt);
    process.off("SIGTERM", interrupt);
}
