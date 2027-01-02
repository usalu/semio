import { isDeepStrictEqual } from "node:util";

type Viewport = Readonly<{ sheet: string; view: string; position: Readonly<{ x: number; y: number }>; table?: Readonly<{ width: number; height: number; columns: number; continues?: string | null }> }>;
type Snapshot = Readonly<{ schedules: Record<string, unknown>; sheets: Record<string, unknown>; viewports: Record<string, Viewport> }>;
type Scope = Readonly<{ schedule: string; sheet: string; paper: readonly [number, number] }>;
export type PendingCancelPorts = Readonly<{
    read(): Promise<Snapshot>;
    arm(): Promise<void>;
    move(): Promise<void>;
    inspect(): Promise<"idle" | "pending" | "ready">;
    cancel(): Promise<void>;
    releaseCancelled(): Promise<void>;
    commit(): Promise<void>;
    reopen(): Promise<void>;
    pause(): Promise<void>;
    now(): number;
    signal?: AbortSignal;
}>;

/** 🧪 Exercises a held measurement across cancellation, late completion and a fresh placement. */
export async function schedulePendingCancelV1(ports: PendingCancelPorts, scope: Scope, deadlineMs = 30_000) {
    if (!Number.isSafeInteger(deadlineMs) || deadlineMs < 1 || deadlineMs > 120_000) throw Error("Invalid deadline");
    const before = await ports.read();
    if (!Object.hasOwn(before.schedules, scope.schedule) || !Object.hasOwn(before.sheets, scope.sheet) ||
        Object.values(before.viewports).some(v => v.view === scope.schedule)) throw Error("Invalid first-placement fixture");
    const observe = async (wanted: "pending" | "ready") => {
        const start = ports.now();
        for (let i = 0; i < 512; i++) {
            ports.signal?.throwIfAborted();
            if (ports.now() - start > deadlineMs) break;
            const state = await ports.inspect();
            if (ports.now() - start > deadlineMs) break;
            if (state === wanted) return;
            if (wanted === "pending" && state === "ready") throw Error("Measurement completed before pending was observed");
            await ports.pause();
        }
        throw Error("Schedule " + wanted + " was not observed");
    };
    await ports.arm();
    await ports.move();
    await observe("pending");
    if (!isDeepStrictEqual(before, await ports.read())) throw Error("Pending measurement changed the document");
    await ports.cancel();
    if (!isDeepStrictEqual(before, await ports.read())) throw Error("Cancellation changed the document");
    await ports.releaseCancelled();
    if (await ports.inspect() !== "idle" || !isDeepStrictEqual(before, await ports.read())) throw Error("Cancelled result became visible or wrote the document");
    await ports.arm();
    await ports.move();
    await observe("ready");
    if (!isDeepStrictEqual(before, await ports.read())) throw Error("Retry preview changed the document");
    await ports.commit();
    const placed = await ports.read();
    if (!isDeepStrictEqual(before.schedules, placed.schedules) || !isDeepStrictEqual(before.sheets, placed.sheets) ||
        Object.entries(before.viewports).some(([id, viewport]) => !isDeepStrictEqual(viewport, placed.viewports[id]))) throw Error("Placement changed existing source");
    const added = Object.entries(placed.viewports).filter(([id]) => !Object.hasOwn(before.viewports, id));
    if (added.length !== 1) throw Error("Placement did not add exactly one viewport");
    const [id, viewport] = added[0]!;
    if (viewport.sheet !== scope.sheet || viewport.view !== scope.schedule || viewport.table?.width !== scope.paper[0] ||
        viewport.table.height !== 0 || viewport.table.columns !== 1 || viewport.table.continues != null ||
        ![viewport.position.x, viewport.position.y].every(Number.isFinite)) throw Error("Unexpected placed viewport");
    await ports.reopen();
    if (!isDeepStrictEqual(placed, await ports.read())) throw Error("Placement did not survive reopening");
    return { viewportId: id };
}
