import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { browserSuiteIdentityV1, captureBrowserSuiteV1 } from "./bim-browser-suite.mjs";
import { expectedGapChecksV1 } from "./bim-acceptance-runner.mjs";
import { verifyPagesSuiteEvidenceV1 } from "./bim-pages-visual-verdict.mjs";
import { bimFinalSourceNamesV1 } from "./bim-final-source.ts";
import { promoteBimPagesWithVerifiedEvidenceV1 } from "./bim-pages-promotion.ts";
import vectors from "./bim-browser-profile.vectors.json";

test("the successor browser capsule includes both mounted Schedule Place checks", async () => {
    const folder = await mkdtemp(join(import.meta.dirname, "🗑️generated", "bp-"));
    using db = new Database(":memory:");
    const count = db.query("SELECT COUNT(*) AS count FROM json_each(?1)");
    const scenarioNames = db.query("SELECT value AS name FROM json_each(?1) WHERE value = 'sheet-first-schedule-place' OR value = 'sheet-first-schedule-place-de' ORDER BY value");
    try {
        const digests = new Set<string>();
        for (const { profile, count: size, checks } of vectors) {
            const identity = await browserSuiteIdentityV1({ profile });
            await writeFile(join(folder, "pages-browser-suite.json"), JSON.stringify(identity.manifest, null, 2) + "\n");
            expect(await verifyPagesSuiteEvidenceV1(folder, identity.digest)).toBe(profile);
            expect(count.get(JSON.stringify(identity.manifest.files))).toEqual({ count: size });
            expect(identity.manifest.files.length).toBe(size);
            digests.add(identity.digest);
            const suite = await captureBrowserSuiteV1({ folder, sourceRoot: resolve("."), profile });
            try {
                expect(suite.digest).toBe(identity.digest);
                expect(await suite.verify()).toBe(true);
                const runner = await import(pathToFileURL(join(suite.root, "bim-acceptance-runner.mjs")).href);
                const verifier = await import(pathToFileURL(join(suite.root, "bim-pages-visual-verdict.mjs")).href);
                expect(await verifier.verifyPagesSuiteEvidenceV1(folder, identity.digest)).toBe(profile);
                const capsuleChecks = await runner.expectedGapChecksV1("gaps-views");
                const sortChecks = (rows: { check: string }[]) => [...rows].sort((a, b) => a.check.localeCompare(b.check));
                expect(sortChecks(await expectedGapChecksV1("gaps-views", undefined, profile))).toEqual(sortChecks(capsuleChecks));
                const all = capsuleChecks.map((row: { check: string }) => row.check);
                expect(scenarioNames.all(JSON.stringify(all))).toEqual(checks.map(name => ({ name })));
                expect(all.filter((check: string) => checks.includes(check)).sort()).toEqual(checks);
            } finally {
                await suite.close();
            }
        }
        expect(digests.size).toBe(2);
        await expect(browserSuiteIdentityV1({ profile: "unknown" })).rejects.toThrow("Unknown browser suite profile");
    } finally {
        await rm(folder, { recursive: true, force: true });
    }
});

test("Pages promotion refuses the standard browser suite for the successor receipt", async () => {
    const root = await mkdtemp(join(import.meta.dirname, "🗑️generated", "bp-"));
    const checkout = join(root, "checkout");
    const candidate = join(root, "candidate");
    const candidatePin = "1".repeat(64);
    const baseline = join(root, "baseline.json");
    const baselinePin = "2".repeat(64);
    const write = async (name: string, value: unknown) => {
        const path = join(root, name);
        const bytes = Buffer.from(JSON.stringify(value, null, 2) + "\n");
        await writeFile(path, bytes);
        return { path, pin: Bun.SHA256.hash(bytes, "hex") };
    };
    try {
        const suite = await browserSuiteIdentityV1();
        await write("pages-browser-suite.json", suite.manifest);
        const source = await write(bimFinalSourceNamesV1[1], { schema: "fixture" });
        const build = await write("build.json", { candidateReceipt: source.pin });
        const browser = await write("browser.json", { suiteSha256: suite.digest });
        const visual = await write("visual.json", {});
        const speed = await write("speed.json", {});
        const upgrade = await write("upgrade.json", {});
        const mountedDxf = await write("dxf.json", {});
        const review = await write("review.json", {
            schema: "semio.bim.pages-pending-review/v1", candidate, candidatePin, checkout, baseline, baselinePin, build,
            sourcePin: source.pin, mountedDxf, browser, speed, upgrade,
        });
        await expect(promoteBimPagesWithVerifiedEvidenceV1({
            root, checkout, baseline, baselinePin, review, visual, apply: true, signal: new AbortController().signal,
        }, async () => {})).rejects.toThrow("Browser suite profile differs from the guarded BIM source");
    } finally {
        await rm(root, { recursive: true, force: true });
    }
});
