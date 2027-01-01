import { expect, test } from "bun:test";
import { join } from "node:path";
import { establishedNativeFollowups, predecessor, successorSourceLayers } from "./bim-release-successor.ts";
import { bimReleaseFollowupCountV1, bimReleaseToolingReviewPinV1 } from "./bim-candidate-source-run.ts";

const folder = import.meta.dir, root = join(folder, "🗑️generated");
const hash = (bytes: Uint8Array) => Bun.SHA256.hash(bytes, "hex");

test("the successor supersedes the product source while preserving the approved native and packaging route", async () => {
    const selection = await Bun.file(join(root, "bim-release-successor-selection.json")).bytes();
    expect(hash(selection)).toBe("e8064ccb3677ffa72bf008cc392126214abcd85c49a4c58714205bf38d6b641f");
    const row = JSON.parse(new TextDecoder().decode(selection));
    expect(row.supersedes).toBe(predecessor.selectionPin);
    expect(hash(await Bun.file(join(root, "bim-lock-continuation-selection.json")).bytes())).toBe(predecessor.selectionPin);
    expect(hash(await Bun.file(join(folder, "bim-candidate-source-run.ts")).bytes())).toBe(predecessor.runnerPin);
    expect(hash(await Bun.file(join(folder, "bim-release-successor.ts")).bytes())).toBe(row.runnerPin);
    expect(hash(await Bun.file(join(root, "anw-source.json")).bytes())).toBe(row.anchorPin);
    const layers = successorSourceLayers(folder, row.reviewPin);
    expect(establishedNativeFollowups.length + layers.length).toBe(bimReleaseFollowupCountV1);
    expect(layers.at(-1)?.reviewPin).toBe(bimReleaseToolingReviewPinV1);
    expect(layers.at(-1)?.output).toBe(join(root, "bim-candidate-source-release.json"));
    for (const layer of layers) expect(hash(await Bun.file(layer.review).bytes())).toBe(layer.reviewPin);
    const successor = await Bun.file(join(root, "bim-release-successor-review.json")).json();
    const viewerReview = await Bun.file(join(folder, "bim-viewer-publication-contract-review.json")).json();
    const [fix] = viewerReview.changes;
    expect(successor.changes.find(change => change.path === fix.path)).toEqual(fix);
});
