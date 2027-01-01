import { isDeepStrictEqual } from "node:util";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";

type Raster = Readonly<{ width: number; height: number; pixels: Uint8Array | Uint8ClampedArray }>;
export type SchedulePoint = readonly [x: number, y: number];
export type ScheduleRectangle = readonly [x: number, y: number, width: number, height: number];

/** 🧭 Finds a changed outline with two horizontal edges and both side rails at the input anchor. */
export function schedulePreviewRectangleV1(before: Raster, frame: Raster, anchor: SchedulePoint): ScheduleRectangle | null {
    const { width, height } = before;
    if (!Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0 ||
        width * height > 4_000_000 || frame.width !== width || frame.height !== height ||
        before.pixels.length !== width * height * 4 || frame.pixels.length !== before.pixels.length ||
        !anchor.every(Number.isFinite)) throw Error("Invalid screenshot geometry");
    const x0 = Math.round(anchor[0]), y0 = Math.round(anchor[1]);
    if (x0 < 7 || y0 < 7 || x0 >= width - 48 || y0 >= height - 8) throw Error("Schedule witness is too close to the screenshot edge");
    const left = x0 - 5, right = Math.min(width - 2, x0 + Math.ceil(width * 0.72));
    const top = y0 - 5, bottom = Math.min(height - 2, y0 + Math.ceil(height * 0.72));
    const mask = new Uint8Array((right - left + 1) * (bottom - top + 1));
    const stride = right - left + 1;
    const minWidth = Math.max(34, Math.round(width * 0.065));
    const index = (x: number, y: number) => (y - top) * stride + x - left;
    for (let y = top; y <= bottom; y++) for (let x = left; x <= right; x++) {
        const i = (y * width + x) * 4;
        const delta = Math.abs(before.pixels[i]! - frame.pixels[i]!) +
            Math.abs(before.pixels[i + 1]! - frame.pixels[i + 1]!) +
            Math.abs(before.pixels[i + 2]! - frame.pixels[i + 2]!);
        if (delta >= 48) mask[index(x, y)] = 1;
    }
    const edge = (y: number): readonly [left: number, right: number] | null => {
        let start = -1, end = -1, count = 0;
        for (let x = left; x <= right; x++) {
            if (!mask[index(x, y)]) continue;
            if (start < 0) start = x;
            end = x;
            count++;
        }
        if (start < 0 || Math.abs(start - x0) > 5 || end - start < minWidth || count < (end - start + 1) * 0.31) return null;
        return [start, end];
    };
    const rail = (x: number, first: number, last: number): boolean => {
        let ink = 0;
        for (let y = first; y <= last; y++) {
            for (let p = Math.max(left, x - 1); p <= Math.min(right, x + 1); p++) {
                if (mask[index(p, y)]) {
                    ink++;
                    break;
                }
            }
        }
        return ink >= Math.max(2, (last - first + 1) * 0.34);
    };
    const topEdges = new Array<readonly [number, number, number]>();
    for (let y = top; y <= y0 + 5; y++) {
        const found = edge(y);
        if (found) topEdges.push([y, ...found]);
    }
    topEdges.sort(([a], [b]) => Math.abs(a - y0) - Math.abs(b - y0));
    for (const [upper, x1, x2] of topEdges) {
        for (let lower = bottom; lower >= upper + 3; lower--) {
            const found = edge(lower);
            if (!found || Math.abs(found[0] - x1) > 3 || Math.abs(found[1] - x2) > 3) continue;
            if (rail(x1, upper, lower) && rail(x2, upper, lower)) return [x1, upper, x2 - x1, lower - upper];
        }
    }
    return null;
}

/** 🎨 Distinguishes painted table content from a stale outlined hover at the same bounds. */
export function schedulePreviewInteriorChangedV1(ready: Raster, frame: Raster, rectangle: ScheduleRectangle): boolean {
    const { width, height } = ready;
    const [x, y, w, h] = rectangle;
    if (frame.width !== width || frame.height !== height || frame.pixels.length !== ready.pixels.length ||
        ready.pixels.length !== width * height * 4 || width * height > 4_000_000 ||
        !rectangle.every(Number.isSafeInteger) || x < 0 || y < 0 || w < 5 || h < 4 || x + w >= width || y + h >= height) return false;
    let count = 0;
    for (let row = y + 2; row < y + h - 1; row++) for (let column = x + 3; column < x + w - 2; column++) {
        const i = (row * width + column) * 4;
        const delta = Math.abs(ready.pixels[i]! - frame.pixels[i]!) +
            Math.abs(ready.pixels[i + 1]! - frame.pixels[i + 1]!) +
            Math.abs(ready.pixels[i + 2]! - frame.pixels[i + 2]!);
        if (delta >= 60 && ++count >= 8) return true;
    }
    return false;
}

type TableViewport = Readonly<{
    sheet: string;
    view: string;
    position: Readonly<{ x: number; y: number }>;
    table?: Readonly<{ width: number; height: number; columns: number; continues?: string | null }>;
}>;
type Snapshot = Readonly<{
    schedules: Record<string, unknown>;
    sheets: Record<string, unknown>;
    viewports: Record<string, TableViewport>;
}>;
type Scope = Readonly<{ schedule: string; sheet: string; paper: readonly [width: number, height: number] }>;

/** 📐 Compares moved previews with settled paper and the independently expected table proportions. */
export function assertSchedulePlaceExtentV1(first: ScheduleRectangle, moved: ScheduleRectangle, placed: ScheduleRectangle, paper: Scope["paper"], earlier: readonly ScheduleRectangle[] = []) {
    const trail = [first, ...earlier, moved];
    if (![...trail, placed].every(rect => rect.every(Number.isFinite) && rect[2] > 0 && rect[3] > 0) ||
        !paper.every(value => Number.isFinite(value) && value > 0)) throw Error("Nonfinite Schedule Place geometry");
    if (trail.slice(1).some((rect, i) => Math.hypot(rect[0] - trail[i]![0], rect[1] - trail[i]![1]) < 22)) throw Error("Schedule preview did not follow the pointer");
    const near = (a: number, b: number) => Math.abs(a - b) <= 2.5;
    for (const rect of trail) {
        if (!near(rect[2], placed[2]) || !near(rect[3], placed[3])) throw Error("Schedule preview bounds differ from the committed table");
    }
    if (!near(moved[0], placed[0]) || !near(moved[1], placed[1])) throw Error("The measured table did not land under the Place pointer");
    if (!near(placed[3], placed[2] * paper[1] / paper[0])) throw Error("Committed sheet did not draw the expected canonical table proportions");
}

function newViewport(before: Snapshot, after: Snapshot, scope: Scope) {
    if (!Object.hasOwn(before.schedules, scope.schedule) || !Object.hasOwn(before.sheets, scope.sheet)) throw Error("Schedule fixture is not mounted");
    if (Object.values(before.viewports).some(row => row.view === scope.schedule)) throw Error("Fixture is not the first placement of the schedule");
    if (Object.entries(before.viewports).some(([id, viewport]) => !isDeepStrictEqual(viewport, after.viewports[id]))) throw Error("Existing paper viewports changed");
    const added = Object.entries(after.viewports).filter(([id]) => !Object.hasOwn(before.viewports, id));
    if (added.length !== 1) throw Error("Sheet Place did not commit exactly one viewport");
    const [id, viewport] = added[0]!;
    if (viewport.sheet !== scope.sheet || viewport.view !== scope.schedule || viewport.table?.width !== scope.paper[0] ||
        viewport.table.height !== 0 || viewport.table.columns !== 1 || viewport.table.continues != null ||
        ![viewport.position.x, viewport.position.y].every(Number.isFinite)) throw Error("The placed viewport does not match the selected schedule and standard frame");
    return { id, viewport };
}

type Site = "first" | "target" | "retry";
type Frame = Readonly<Partial<Record<Site, ScheduleRectangle | null>>>;
type Phase = "preview" | "committed";
export type SchedulePlaceAcceptancePorts = Readonly<{
    read(name: string): Promise<Snapshot>;
    arm(): Promise<void>;
    move(which: Site): Promise<void>;
    inspect(which: Site, phase: Phase): Promise<Frame>;
    cancel(): Promise<void>;
    commit(): Promise<void>;
    reopen(): Promise<void>;
    pause(): Promise<void>;
    now(): number;
    signal?: AbortSignal;
}>;

/** 👁️ Requires the first-placement outline to repaint, cancel and commit through mounted controls. */
export async function schedulePlaceAcceptanceV1(ports: SchedulePlaceAcceptancePorts, scope: Scope, deadlineMs = 30_000) {
    if (!Number.isSafeInteger(deadlineMs) || deadlineMs < 1 || deadlineMs > 120_000) throw Error("Invalid Schedule witness deadline");
    const checked = async <T>(effect: () => Promise<T>) => {
        ports.signal?.throwIfAborted();
        const value = await effect();
        ports.signal?.throwIfAborted();
        return value;
    };
    const before = await checked(() => ports.read("before"));
    const observe = async (label: string, site: Site, phase: Phase, present: boolean, start = ports.now()) => {
        for (let attempt = 0; attempt < 512; attempt++) {
            if (ports.now() - start > deadlineMs) break;
            const frame = await checked(() => ports.inspect(site, phase));
            const rect = frame[site] ?? null;
            const clean = Object.entries(frame).every(([anchor, extent]) => anchor === site || extent === null);
            const observedMs = ports.now() - start;
            if (observedMs <= deadlineMs && clean && Boolean(rect) === present) return { rect, observedMs };
            await checked(() => ports.pause());
        }
        throw Error(label + " was not visibly observed");
    };
    await checked(() => ports.arm());
    const firstStart = ports.now();
    await checked(() => ports.move("first"));
    const first = await observe("First Schedule preview", "first", "preview", true, firstStart);
    const movedStart = ports.now();
    await checked(() => ports.move("target"));
    const moved = await observe("Moved Schedule preview", "target", "preview", true, movedStart);
    await checked(() => ports.cancel());
    await observe("Cancelled Schedule preview removal", "target", "preview", false);
    const cancelled = await checked(() => ports.read("cancelled"));
    if (!isDeepStrictEqual(before, cancelled)) throw Error("Cancelling Schedule Place wrote a viewport or changed its source");
    await checked(() => ports.arm());
    const retryStart = ports.now();
    await checked(() => ports.move("retry"));
    const retried = await observe("Retried Schedule preview", "retry", "preview", true, retryStart);
    const commitStart = ports.now();
    await checked(() => ports.commit());
    const placed = await observe("Committed Schedule viewport", "retry", "committed", true, commitStart);
    assertSchedulePlaceExtentV1(first.rect!, retried.rect!, placed.rect!, scope.paper, [moved.rect!]);
    const committed = await checked(() => ports.read("placed"));
    const { id, viewport } = newViewport(before, committed, scope);
    await checked(() => ports.reopen());
    const restored = await checked(() => ports.read("reopened"));
    if (!isDeepStrictEqual(restored.viewports[id], viewport)) throw Error("The placed Schedule did not survive reopening");
    return { viewportId: id, firstMs: first.observedMs, movedMs: moved.observedMs, retriedMs: retried.observedMs, placedMs: placed.observedMs };
}

type Driver = import("./bim-editor-driver.ts").Driver;
type LiveScope = Scope & Readonly<{ name: string; language: "en" | "de" }>;
type LiveHooks = Readonly<{
    read(name: string): Promise<Snapshot>;
    reopen(): Promise<void>;
    signal?: AbortSignal;
}>;

async function screenshotRectangles(driver: Driver, baseline: Buffer, frame: Buffer, anchors: Partial<Record<Site, SchedulePoint>>, site: Site, ghost?: Buffer): Promise<Frame> {
    async function witness({ base, next, prior, anchors, site }: { base: string; next: string; prior: string | null; anchors: Partial<Record<Site, SchedulePoint>>; site: Site },
        detect: typeof schedulePreviewRectangleV1, hasInterior: typeof schedulePreviewInteriorChangedV1) {
        const decode = async (encoded: string): Promise<Raster> => {
            const bytes = Uint8Array.from(atob(encoded), character => character.charCodeAt(0));
            const bitmap = await createImageBitmap(new Blob([bytes], { type: "image/png" }));
            try {
                const { width, height } = bitmap;
                if (!width || !height || width * height > 4_000_000) throw Error("Unbounded Sheet image");
                const surface = new OffscreenCanvas(width, height).getContext("2d");
                if (!surface) throw Error("No 2D context for the Sheet witness");
                surface.drawImage(bitmap, 0, 0);
                return { width, height, pixels: surface.getImageData(0, 0, width, height).data };
            } finally { bitmap.close(); }
        };
        const [before, frame] = await Promise.all([decode(base), decode(next)]);
        const result: Partial<Record<Site, ScheduleRectangle | null>> = {};
        for (const [key, anchor] of Object.entries(anchors) as [Site, SchedulePoint][]) result[key] = detect(before, frame, anchor);
        const rectangle = result[site];
        if (rectangle && prior && !hasInterior(await decode(prior), frame, rectangle)) result[site] = null;
        return result;
    }
    const argumentsJson = JSON.stringify({ base: baseline.toString("base64"), next: frame.toString("base64"), prior: ghost?.toString("base64") ?? null, anchors, site });
    return driver.page.evaluate(`(${witness})(${argumentsJson}, (${schedulePreviewRectangleV1}), (${schedulePreviewInteriorChangedV1}))`);
}

/** 🧪 Runs the witness using the authored Library selection and physical Sheet pointer. */
export async function mountedSchedulePlaceV1(driver: Driver, scope: LiveScope, hooks: LiveHooks) {
    const sheet = driver.surface("sheet");
    const capture = (): Promise<Buffer> => sheet.screenshot({ scale: "css", timeout: 5000 });
    const targets = { first: [0.23, 0.38], target: [0.37, 0.52], retry: [0.30, 0.45] } as const;
    const message = scope.language === "de" ? { library: "Bibliothek", group: "Bauteillisten", armed: "Ansicht platzieren" } :
        { library: "Library", group: "Schedules", armed: "Place View" };
    const placementPoints = new Map<Site, SchedulePoint>();
    let blank: Buffer | undefined, ready: Buffer | undefined, printed: Buffer | undefined;
    const move = async (site: Site) => {
        const point = await driver.within("sheet", ...targets[site]);
        placementPoints.set(site, point);
        await driver.page.mouse.move(...point);
    };
    const inspect = async (site: Site, phase: Phase) => {
        const box = await sheet.boundingBox();
        if (!blank || !placementPoints.has(site) || !box || (phase === "committed" && !ready)) throw Error("Missing mounted Schedule witness input");
        const captured = await capture();
        const anchors = Object.fromEntries([...placementPoints].map(([key, point]) => [key, [point[0] - box.x, point[1] - box.y] as const]));
        const frame = await screenshotRectangles(driver, blank, captured, anchors, site, phase === "committed" ? ready : undefined);
        const accepted = frame[site] && Object.entries(frame).every(([key, rect]) => key === site || rect === null);
        if (phase === "preview" && site === "retry" && accepted) ready = captured;
        if (phase === "committed" && accepted) printed = captured;
        return frame;
    };
    const arm = async () => {
        await driver.focus("sheet");
        await driver.panel(message.library);
        const group = driver.node("bim-library.schedule");
        const row = group.getByRole("treeitem", { name: scope.name, exact: true });
        if (!(await driver.visible(row))) {
            const expand = driver.page.getByRole("button", { name: message.group, exact: true }).locator("visible=true").first();
            if (await driver.visible(expand)) await driver.click(expand);
        }
        await row.waitFor({ state: "visible", timeout: 10_000 });
        await driver.click(row);
        if ((await row.getAttribute("aria-selected")) !== "true") throw Error("The authored schedule row did not become selected");
        await sheet.focus();
        blank ??= await capture();
        ready = undefined;
        await driver.press("Shift+V");
        await driver.frame("sheet").locator('[data-slot="window-tool-announcement"]').getByText(message.armed).waitFor({ state: "visible", timeout: 10_000 });
    };
    const receipt = await schedulePlaceAcceptanceV1({
        ...hooks, arm, move, inspect,
        cancel: () => driver.press("Escape"),
        async commit() {
            const point = placementPoints.get("retry");
            if (!point || !ready) throw Error("Schedule Place has no measured target");
            await driver.click([point[0], point[1]]);
        },
        pause: () => driver.page.waitForTimeout(33),
        now: () => performance.now(),
    }, scope);
    if (!ready || !printed) throw Error("Schedule witness lost its accepted images");
    const stem = `sheet-schedule-place-${scope.language}`;
    const screenshot = `${stem}-preview.png`;
    await writeFile(join(driver.out, screenshot), ready, { flag: "wx" });
    await writeFile(join(driver.out, `${stem}-committed.png`), printed, { flag: "wx" });
    await writeFile(join(driver.out, `${stem}-timing.json`), JSON.stringify(receipt, null, 2) + "\n", { flag: "wx" });
    return { ...receipt, screenshot };
}
