import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { lstat, mkdtemp, readFile, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { withBimReviewedSourceLayerV1 } from "./bim-candidate-layer.ts";
import { publishBimCandidateReceiptV1 } from "./bim-candidate-ledger.ts";
import { runBimSourceHandoffV1 } from "./bim-candidate-source-run.ts";
import { withBimContinuationLeaseV1 } from "./bim-lock-continuation.ts";
import { establishedNativeFollowups, successorSourceLayers } from "./bim-release-successor.ts";
import { bimFinalSourceNamesV1 } from "./bim-final-source.ts";

const productName = "bim-candidate-source-schedule-outline-product.json";
const releaseName = bimFinalSourceNamesV1[1];
const productPin = "7b2dedaa030c4a268b910a50a52857d57eea9b71aa2921422555a36d7b9ce46f";
const reportPin = "63bc94f44fbc4bfd00362ec7bbbe5a543ea514594992e1daf962565fa567035a";
const selectionPin = "1c997d5584cae6b1dba4ab624fbbd070bc60ff55de9c256c044de04dbc0a70ce";
const reviewPin = "f798f3a0fbe288014e0e2a422db3cff93ed65a205c8d045b582696cebc412f5a";
const nativeResolver = "20261231T160934492Z-52946-eoa579";
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");
const parse = (bytes: Uint8Array) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes));

/** 🧭 Retains the five shared source layers and gives the alternate product and tooling distinct receipts. */
export function scheduleOutlineSourceLayersV1(folder: string) {
    const root = join(folder, "🗑️generated");
    const layers = successorSourceLayers(folder, productPin);
    return [
        ...layers.slice(0, 5),
        { review: join(root, "schedule-outline-document-product", "review.json"), reviewPin: productPin, output: join(root, productName) },
        { ...layers[6]!, output: join(root, releaseName) },
    ];
}

/** 🔐 Identifies the only checkpoint paths this alternate source route may write. */
export function isBimScheduleOutlineOutputV1(root: string, path: string) {
    return path === join(root, productName) || path === join(root, releaseName);
}

async function main(mode: string) {
    assert.ok(mode === "--check" || mode === "--capture", "Use --check or --capture for the Schedule and Outline source draft");
    const ticket = import.meta.dirname;
    const root = join(ticket, "🗑️generated");
    const controller = new AbortController();
    const { signal } = controller;
    const cancel = () => controller.abort(new Error("Schedule and Outline draft capture cancelled"));
    process.once("SIGINT", cancel);
    process.once("SIGTERM", cancel);
    const read = async (path: string) => {
        signal.throwIfAborted();
        try {
            assert.ok((await lstat(path)).isFile(), "Expected an owned physical file");
            return await readFile(path, { signal });
        } catch (error) {
            if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
            throw error;
        }
    };
    const pinned = async (path: string, digest: string) => {
        const bytes = await read(path);
        assert.ok(bytes && sha(bytes) === digest, "Reviewed input differs " + path);
        return bytes;
    };
    const layers = scheduleOutlineSourceLayersV1(ticket);
    const product = layers[5]!;
    let pending: string | undefined;
    const missing = new Error("Schedule and Outline source checkpoint pending");
    try {
        const start = async () => {
            const selection = parse(await pinned(join(root, "bim-release-selection-r09.json"), selectionPin));
            const native = await read(join(process.cwd(), ".cache", "f", "runs", nativeResolver, "run.json"));
            assert.ok(native, "Missing terminal resolver run");
            const resolver = parse(native);
            assert.ok(resolver.id === nativeResolver && resolver.state === "finished" && resolver.exitCode === 0, "Original native closure is incomplete");
            const reportPath = join(root, "bim-lock-verification-frozen-anw-pre-landing.json");
            const report = parse(await pinned(reportPath, reportPin));
            assert.equal(report.nativeCustody?.id, nativeResolver);
            const review = parse(await pinned(product.review, product.reviewPin));
            assert.equal(review.changes.length, 144);
            for (const row of review.changes) await pinned(join(dirname(product.review), row.after), row.after);
            try {
                const result = await runBimSourceHandoffV1({
                    root, anchorPath: join(root, "anw-source.json"), anchorPin: selection.anchorPin,
                    reportPath, reportPin, reviewPin, followups: establishedNativeFollowups, layers, signal,
                }, {
                    read,
                    execute: async (script, args) => {
                        const output = script === "bim-candidate-assembly.ts" ?
                            join(root, "bim-candidate-source.json") : args.at(-1)!;
                        if (mode === "--check") {
                            pending = output;
                            throw missing;
                        }
                        assert.ok(script === "bim-candidate-layer.ts" && isBimScheduleOutlineOutputV1(root, output),
                            "Wait for the shared native source checkpoint " + output);
                        if (output === product.output) {
                            const [parentPath, parentPin, reviewPath, selectedPin] = args;
                            assert.ok(parentPath && parentPin && reviewPath === product.review && selectedPin === product.reviewPin);
                            const parent = parse(await pinned(parentPath, parentPin));
                            const work = await mkdtemp(join(root, "sh-"));
                            let complete = false;
                            try {
                                const result = await withBimReviewedSourceLayerV1({
                                    parent, live: process.cwd(), work, review, objects: dirname(product.review), signal,
                                    environment: { ...process.env, SEMIO_LANGUAGE: "en" },
                                }, {}, async (held, closed) => ({
                                    ...parent, origin: held.origin, root: held.root, digest: held.digest, files: held.files, links: held.links,
                                    followups: [...parent.followups, closed.receipt],
                                    sourceLayer: { parentReceipt: parentPin, reviewReceipt: selectedPin, ...closed },
                                }));
                                await publishBimCandidateReceiptV1(output, result, signal);
                                complete = true;
                            } finally {
                                if (!complete) await rm(work, { recursive: true, force: true });
                            }
                            return;
                        }
                        const child = spawn("repo", ["tools", "exec", "--light", "bun", "--", join(ticket, script), ...args],
                            { signal, stdio: "inherit", env: { ...process.env, SEMIO_LANGUAGE: "en" } });
                        const status = await new Promise<number | null>((resolve, reject) => {
                            child.once("error", reject);
                            child.once("close", resolve);
                        });
                        assert.equal(status, 0, "Alternate release tooling source failed");
                    },
                });
                console.log(JSON.stringify({ status: "sealed", path: result.path, pin: result.pin, digest: result.source.digest }));
            } catch (error) {
                if (error !== missing) throw error;
                console.log(JSON.stringify({ status: "pending", checkpoint: pending, productPin }));
            }
        };
        if (mode === "--capture") await withBimContinuationLeaseV1(join(root, "bim-lock-continuation-owner"), start);
        else await start();
    } finally {
        process.off("SIGINT", cancel);
        process.off("SIGTERM", cancel);
    }
}

if (import.meta.main) {
    assert.equal(process.argv.length, 3);
    await main(process.argv[2]!);
}
