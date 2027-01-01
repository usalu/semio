import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { assertSchedulePlaceExtentV1, schedulePlaceAcceptanceV1, schedulePreviewInteriorChangedV1, schedulePreviewRectangleV1, type SchedulePlaceAcceptancePorts, type ScheduleRectangle } from "./bim-schedule-place-mounted.ts";

const vectors = await Bun.file(import.meta.dir + "/bim-schedule-place-mounted.vectors.json").json();
const { width, height } = vectors.frame;
const origin = vectors.origin as [number, number];
const target = vectors.moved as [number, number];
const paper = [vectors.paperWidth, vectors.paperHeight] as const;
const frame = () => ({ width, height, pixels: new Uint8Array(width * height * 4) });
const mark = (bytes: Uint8Array, x: number, y: number) => bytes.fill(255, (y * width + x) * 4, (y * width + x) * 4 + 3);

test("detects an actual rectangle in dashed and committed Sheet rasters", () => {
    for (const row of vectors.raster) {
        const blank = frame(), next = frame();
        const x = origin[0] + (row.offset?.[0] ?? 0), y = origin[1] + (row.offset?.[1] ?? 0);
        const w = vectors.width, h = row.height ?? 5;
        const horizontal = (at: number) => {
            for (let i = 0; i <= w; i++) if (!row.dash || (i % 8) < 5 || i === w) mark(next.pixels, x + i, at);
        };
        horizontal(y);
        if (!row.labelOnly) {
            if (!row.noBottom) horizontal(y + h);
            if (row.separator) horizontal(y + row.separator);
            for (let k = 0; k < h; k++) if (!row.dash || k % 6 < 4) {
                mark(next.pixels, x, y + k);
                if (!row.noRail) mark(next.pixels, x + w, y + k);
            }
        }
        expect(schedulePreviewRectangleV1(blank, next, origin), row.name).toEqual(row.expected);
    }
});

test("rejects fixed-height r09 preview and requires new ink in the committed table", () => {
    const first = [...origin, vectors.width, 5] as ScheduleRectangle;
    const final = [...target, vectors.width, 5] as ScheduleRectangle;
    expect(() => assertSchedulePlaceExtentV1(first, final, final, paper)).not.toThrow();
    expect(() => assertSchedulePlaceExtentV1(
        [...origin, vectors.width, 17], [...target, vectors.width, 17], final, paper,
    )).toThrow("bounds differ");
    expect(() => assertSchedulePlaceExtentV1(first, first, final, paper)).toThrow("follow the pointer");
    using db = new Database(":memory:");
    const oracle = db.query("SELECT abs(?1 - ?2*?3/?4) <= 2.5 AS matches");
    expect(oracle.get(5, vectors.width, paper[1], paper[0])).toEqual({ matches: 1 });
    expect(oracle.get(17, vectors.width, paper[1], paper[0])).toEqual({ matches: 0 });
    const ready = frame(), committed = frame();
    expect(schedulePreviewInteriorChangedV1(ready, ready, final)).toBe(false);
    for (let x = target[0] + 8; x < target[0] + 25; x++) mark(committed.pixels, x, target[1] + 2);
    expect(schedulePreviewInteriorChangedV1(ready, committed, final)).toBe(true);
});

function trial(problem?: "write-on-cancel" | "stale-commit" | "lost-on-reopen" | "abort-inspect" | "stale-first" | "stale-after-cancel" | "stale-retry") {
    const first = [...origin, vectors.width, 5] as ScheduleRectangle;
    const final = [...target, vectors.width, 5] as ScheduleRectangle;
    const retry = [...vectors.retry, vectors.width, 5] as ScheduleRectangle;
    const scope = { schedule: "doors", sheet: "paper", paper };
    const before = { schedules: { doors: {} }, sheets: { paper: {} }, viewports: {} };
    const placed = { ...before, viewports: { vp: { sheet: "paper", view: "doors", position: { x: 90, y: 120 }, table: { width: 180, height: 0, columns: 1 } } } };
    const abort = new AbortController();
    let arms = 0, cancelled = false;
    let elapsed = 0, hasHover = false, didCommit = false, reopened = false, painted = false;
    const ports: SchedulePlaceAcceptancePorts = {
        read: async (name) => {
            if (name === "reopened" && !reopened) throw Error("returned before reopen");
            if (name === "placed" && !painted) throw Error("accepted after stale preview");
            return name === "placed" || (name === "cancelled" && problem === "write-on-cancel") ||
                (name === "reopened" && problem !== "lost-on-reopen") ? placed : before;
        },
        arm: async () => { arms++; hasHover = false; },
        move: async () => { hasHover = true; },
        inspect: async (site, phase) => {
            if (problem === "abort-inspect" && arms === 2) {
                await Promise.resolve();
                abort.abort(Error("end browser proof"));
            }
            if (phase === "committed") {
                if (!didCommit || problem === "stale-commit") return {};
                painted = true;
            }
            if (problem === "stale-first" && hasHover && site === "target") return { first, target: final };
            if (problem === "stale-after-cancel" && cancelled && !hasHover) return { first, target: null };
            if (problem === "stale-retry" && site === "retry") return { target: final, retry: null };
            if (!hasHover) return { first: null, target: null, retry: null };
            return { [site]: { first, target: final, retry }[site] };
        },
        cancel: async () => { cancelled = true; hasHover = false; },
        commit: async () => { if (abort.signal.aborted) throw Error("committed after cancellation"); didCommit = true; },
        reopen: async () => { reopened = true; },
        pause: async () => { elapsed += 10; },
        now: () => elapsed,
        signal: abort.signal,
    };
    return schedulePlaceAcceptanceV1(ports, scope, 30);
}

test("requires cancelled work to stay transient and a new viewport to survive reopening", async () => {
    expect((await trial()).viewportId).toBe("vp");
    await expect(trial("write-on-cancel")).rejects.toThrow("Cancelling Schedule Place wrote");
    await expect(trial("stale-commit")).rejects.toThrow("Committed Schedule viewport was not visibly observed");
    await expect(trial("lost-on-reopen")).rejects.toThrow("did not survive reopening");
});

test("an abort during in-flight preview inspection prevents commit", async () => {
    await expect(trial("abort-inspect")).rejects.toThrow("end browser proof");
});

for (const row of vectors.lifecycle) test(row.name, async () => {
    await expect(trial(row.problem)).rejects.toThrow(row.reject);
});
