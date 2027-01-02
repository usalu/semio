import assert from "node:assert/strict";
import { isAbsolute, join } from "node:path";

export const bimCombinedScheduleIntentV1 = "lturn-route-schedule" as const;
export type BimCombinedScheduleIntentV1 = typeof bimCombinedScheduleIntentV1;
export const bimCombinedScheduleFinalSourceNameV1 = "bim-candidate-source-lturn-route-schedule-release.json";
export const bimCombinedScheduleOutlineSourceNameV1 = "bim-candidate-source-lturn-route-schedule-outline.json";
export const bimCombinedScheduleReviewPinV1 = "e1ddfa8d1a5740ccc66a3ebd2437a55089093d1b40042385fa5674b613417eb5";
export const bimCombinedScheduleReviewNameV1 = "bim-input-release-" + bimCombinedScheduleReviewPinV1.slice(0, 20) + ".json";
export const bimCombinedScheduleReviewPathsV1 = 216;
export const bimCombinedScheduleProfileV1 = "schedule-outline" as const;
const toolingPin = "10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b";
const digest = /^[a-f0-9]{64}$/u;

export const bimIfcGeometryFinalSourceNameV1 = "bim-candidate-source-ifc-geometry-release.json";

export const bimFinalSourceNamesV1 = Object.freeze([
    "bim-candidate-source-release.json",
    "bim-candidate-source-schedule-outline-release.json",
    bimIfcGeometryFinalSourceNameV1,
] as const);

/** 🧾 Finds the final owned source receipt with the exact requested pin. */
export async function selectBimFinalSourceV1<T extends Uint8Array>(
    root: string, pin: string, signal: AbortSignal, read: (path: string) => Promise<T | undefined>,
    options?: Readonly<{ intent: BimCombinedScheduleIntentV1 }>,
) {
    assert.ok(isAbsolute(root) && /^[a-f0-9]{64}$/u.test(pin), "Provide an owned final BIM source root and SHA-256");
    assert.ok(options === undefined || options.intent === bimCombinedScheduleIntentV1, "Invalid BIM source intent");
    const names = options ? [bimCombinedScheduleFinalSourceNameV1] : bimFinalSourceNamesV1;
    for (const name of names) {
        signal.throwIfAborted();
        const path = join(root, name);
        const bytes = await read(path);
        signal.throwIfAborted();
        if (bytes && Bun.SHA256.hash(bytes, "hex") === pin) {
            if (options) {
                const parentBytes = await read(join(root, bimCombinedScheduleOutlineSourceNameV1));
                signal.throwIfAborted();
                assert.ok(parentBytes, "Combined Schedule parent receipt missing");
                const decode = (value: Uint8Array) => JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(value));
                const final = decode(bytes), parent = decode(parentBytes), proof = final.sourceLayer;
                assert.ok(final.schema === "semio.bim.candidate-source/v1" && parent.schema === final.schema &&
                    [final.digest, parent.digest, proof?.receipt, proof?.closure].every(value => typeof value === "string" && digest.test(value)) &&
                    proof.parentReceipt === Bun.SHA256.hash(parentBytes, "hex") && proof.parentDigest === parent.digest &&
                    proof.reviewReceipt === toolingPin && parent.sourceLayer?.reviewReceipt === bimCombinedScheduleReviewPinV1 &&
                    ["sourceCut", "closure", "reportPin", "reviewPin"].every(key => digest.test(final[key] ?? "") && final[key] === parent[key]) &&
                    Array.isArray(parent.followups) && Array.isArray(final.followups), "Invalid combined Schedule source ancestry");
                assert.deepEqual(final.followups, [...parent.followups, proof.receipt], "Invalid combined Schedule followups");
            }
            const profile = options || name === bimFinalSourceNamesV1[1] ? "schedule-outline" : "standard";
            return { path, bytes, profile } as const;
        }
    }
    throw Error("No final BIM source receipt matches its pin");
}
