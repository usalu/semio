import os,json,re
E=os.path.expanduser("~/.l/raster/second/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/")
L=E+"📚️DocumentLibrary/"
def rd(p): return open(p).read()
def wr(p,s):
    os.makedirs(os.path.dirname(p),exist_ok=True); open(p,'w').write(s)
def sub(p,a,b,n=1):
    s=rd(p); assert s.count(a)==n,(p[-50:],a[:80],s.count(a)); wr(p,s.replace(a,b))

S=L+"🪝️shell/🟦️.tsx"
s=rd(S)
for k in ["    if (document !== null) trackDocumentPictureV1(","    captureRevision: (handle: PluginWasmHandle","  const trackDocumentPictureV1 = createDocumentPictureTrackerV1("]:
    i=s.index(k); j=s.index("\n",i)+1
    if k.startswith("  const") and s[j]=="\n": j+=1
    s=s[:i]+s[j:]
s=s.replace("{ handle, app, instanceId, role }","{ handle, instanceId, role }").replace("type ActiveDocument = Readonly<{ handle: PluginWasmHandle; app: AppDefinition; instanceId: number;","type ActiveDocument = Readonly<{ handle: PluginWasmHandle; instanceId: number;")
s=s.replace('active = { handle, app: primary, instanceId, role: "editor" };','active = { handle, instanceId, role: "editor" };').replace('{ handle, app, instanceId, role: "editor", receipt }','{ handle, instanceId, role: "editor", receipt }')
s=s.replace('  captureRevision?(handle: PluginWasmHandle, app: AppDefinition, instanceId: number): Promise<() => boolean>;\n','')
wr(S,s)
sub(S,"    active = document;\n","    active = document;\n    if (document !== null) documentPictureV1.shown(id);\n")
sub(S,"  async function openInShell(name: string, signal: AbortSignal, run: OpeningRun): Promise<void> {\n","  async function openInShell(name: string, signal: AbortSignal, run: OpeningRun): Promise<void> {\n    documentPictureV1.leaving();\n")
s=rd(S)
k=s.index("  const shown = (id: string, document: ActiveDocument | null): void => {")
s=s[:k]+"  const documentPictureV1 = createDocumentPictureTrackerV1(() => state);\n"+s[k:]
wr(S,s)

wr(L+"🖼️thumbnail/🧬️schema/🔣️.json",json.dumps({"$schema":"http://json-schema.org/draft-07/schema#","title":"Library thumbnail","definitions":{"Policy":{"const":{"edge":256,"smallEdge":128,"maximumBytes":196608,"settleMilliseconds":2000,"idleTimeoutMilliseconds":10000,"intervalMilliseconds":30000,"attempts":3}}}},indent=2,ensure_ascii=False)+"\n")

wr(L+"🖼️thumbnail/🟦️.ts",'''/** 🖼️ The library's small picture of a document, taken from what is already on screen. */
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const THUMBNAIL_POLICY_V1 = schema.definitions.Policy.const;
export type PictureSizeV1 = Readonly<{ width: number; height: number }>;

/** 📐️ The size of the same proportion whose longer side is at most `edge`; a smaller picture keeps its size. */
export function fittedV1({ width, height }: PictureSizeV1, edge: number): PictureSizeV1 {
  const scale = Math.min(1, edge / Math.max(width, height));
  return { width: Math.max(1, Math.round(width * scale)), height: Math.max(1, Math.round(height * scale)) };
}

export type ThumbnailPortsV1 = Readonly<{
  /** Copies the screen before its first await; `"later"` while the shown state is not the saved one, `null` without a picture. */
  picture(id: string, signal: AbortSignal): Promise<Uint8Array | "later" | null>;
  keep(id: string, thumbnail: Uint8Array): Promise<boolean | void>;
  /** Runs `run` once the person and the program are idle. */
  schedule(run: () => void): () => void;
  after(milliseconds: number, run: () => void): () => void;
  now(): number;
  report(error: unknown): void;
}>;

export type ThumbnailKeeperV1 = Readonly<{ saved(id: string, revision: number): void; interrupted(): void; closing(id: string): void; cancel(): void }>;

/** 🗓️ One picture at a time: while idle, at most once per document per interval and once on closing, dropped the moment the person acts; nothing waits for it. */
export function createThumbnailKeeperV1(ports: ThumbnailPortsV1): ThumbnailKeeperV1 {
  type Job = Readonly<{ id: string; revision: number; attempt: number }>;
  const taken = new Map<string, number>(), last = new Map<string, number>();
  let pending: Job | null = null, running: Readonly<{ job: Job; controller: AbortController }> | null = null, unschedule: (() => void) | undefined;
  const arm = (): void => {
    unschedule?.();
    unschedule = undefined;
    if (pending === null || running !== null) return;
    const wait = (last.get(pending.id) ?? -Infinity) + THUMBNAIL_POLICY_V1.intervalMilliseconds - ports.now();
    unschedule = wait > 0 ? ports.after(wait, arm) : ports.schedule(() => void run());
  };
  const run = async (): Promise<void> => {
    const job = pending;
    if (job === null || running !== null) return;
    pending = null;
    const controller = new AbortController();
    running = { job, controller };
    try {
      const picture = await ports.picture(job.id, controller.signal);
      if (controller.signal.aborted) return;
      if (picture === "later") {
        pending ??= job;
        return;
      }
      if (picture === null) return;
      last.set(job.id, ports.now());
      if (await ports.keep(job.id, picture) !== false) taken.set(job.id, job.revision);
    } catch (error) {
      if (controller.signal.aborted) return;
      if (job.attempt < THUMBNAIL_POLICY_V1.attempts) pending ??= { ...job, attempt: job.attempt + 1 };
      else ports.report(error);
    } finally {
      if (running?.controller === controller) running = null;
      arm();
    }
  };
  return Object.freeze({
    saved(id: string, revision: number): void {
      if (taken.get(id) === revision) return;
      if (running !== null) running.controller.abort();
      pending = { id, revision, attempt: 1 };
      arm();
    },
    interrupted(): void {
      if (running !== null) {
        pending ??= running.job;
        running.controller.abort();
        running = null;
      }
      arm();
    },
    closing(id: string): void {
      if (pending?.id !== id) return;
      unschedule?.();
      running?.controller.abort();
      running = null;
      void run();
    },
    cancel(): void {
      pending = null;
      running?.controller.abort();
      arm();
    },
  });
}
''')

wr(L+"🖼️thumbnail/📺️screen/🟦️.ts",'''/** 📺️ The pictures surfaces already show: a surface offers its canvas, the library copies it small; no program is asked to export. */
import { fittedV1, THUMBNAIL_POLICY_V1 } from "../🟦️.ts";

export type ScreenSurfaceV1 = () => HTMLCanvasElement | null;
const surfaces: ScreenSurfaceV1[] = [];

/** 🤲️ Offers a surface's canvas, painted when asked; the answer withdraws it. */
export function offerScreenPictureV1(surface: ScreenSurfaceV1): () => void {
  surfaces.push(surface);
  return () => {
    const at = surfaces.indexOf(surface);
    if (at >= 0) surfaces.splice(at, 1);
  };
}

const png = (canvas: HTMLCanvasElement) => new Promise<Uint8Array | null>((resolve, reject) => canvas.toBlob((blob) => (blob === null ? resolve(null) : blob.arrayBuffer().then((buffer) => resolve(new Uint8Array(buffer)), reject)), "image/png"));

const scaled = (source: HTMLCanvasElement, edge: number): HTMLCanvasElement | null => {
  const canvas = Object.assign(document.createElement("canvas"), fittedV1(source, edge));
  const context = canvas.getContext("2d");
  if (context === null) return null;
  context.drawImage(source, 0, 0, canvas.width, canvas.height);
  return canvas;
};

/** ✂️ A PNG of the newest visible surface, at most the policy's edge and bytes; the screen is copied before the first await. */
export async function screenThumbnailV1(signal: AbortSignal): Promise<Uint8Array | null> {
  let source: HTMLCanvasElement | null = null;
  for (let index = surfaces.length - 1; index >= 0 && source === null; index -= 1) {
    const canvas = surfaces[index]!();
    if (canvas !== null && canvas.isConnected && canvas.width > 0 && canvas.height > 0) source = canvas;
  }
  const copy = source === null ? null : scaled(source, THUMBNAIL_POLICY_V1.edge);
  if (copy === null) return null;
  for (const small of [copy, null]) {
    const canvas = small ?? scaled(copy, THUMBNAIL_POLICY_V1.smallEdge);
    const bytes = canvas === null || signal.aborted ? null : await png(canvas);
    if (signal.aborted || bytes === null) return null;
    if (bytes.byteLength <= THUMBNAIL_POLICY_V1.maximumBytes) return bytes;
  }
  return null;
}
''')

wr(L+"🖼️thumbnail/🌐️browser/🟦️.ts",'''/** 🖼️ Keeps a picture of the shown document in the browser library. */
import { BROWSER_STORE_POLICY_V1, createBrowserStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🟦️.ts";
import { openIndexedRecordStoreV1 } from "../../../../../../🏪️store/🌐️browser-store/🗄️indexed-db/🟦️.ts";
import { createThumbnailKeeperV1, THUMBNAIL_POLICY_V1, type ThumbnailKeeperV1 } from "../🟦️.ts";
import { screenThumbnailV1 } from "../📺️screen/🟦️.ts";

const INTERRUPTIONS = ["pointerdown", "keydown", "wheel"] as const;

const whenIdle = (run: () => void): (() => void) => {
  let idle: number | undefined;
  const timer = window.setTimeout(() => {
    if (window.requestIdleCallback) idle = window.requestIdleCallback(run, { timeout: THUMBNAIL_POLICY_V1.idleTimeoutMilliseconds });
    else run();
  }, THUMBNAIL_POLICY_V1.settleMilliseconds);
  return () => {
    window.clearTimeout(timer);
    if (idle !== undefined) window.cancelIdleCallback(idle);
  };
};

const after = (milliseconds: number, run: () => void): (() => void) => {
  const timer = window.setTimeout(run, milliseconds);
  return () => window.clearTimeout(timer);
};

/** 👀️ Follows the document the shell shows: `shown` names it, `leaving` takes its last picture while it is still on screen. */
export function createDocumentPictureTrackerV1(view: () => Readonly<{ activeId: string | null; failure?: unknown; unsaved?: boolean }>) {
  let open: string | null = null;
  let started: Promise<ThumbnailKeeperV1> | null = null, keeper: ThumbnailKeeperV1 | null = null;

  const start = () => started ??= (async () => {
    const store = await createBrowserStoreV1(await openIndexedRecordStoreV1(), { channel: new BroadcastChannel(BROWSER_STORE_POLICY_V1.name) });
    const made = keeper = createThumbnailKeeperV1({
      async picture(id, signal) {
        if (open !== id || view().activeId !== id || view().failure) return null;
        if (view().unsaved) return "later";
        return screenThumbnailV1(signal);
      },
      keep: async (id, thumbnail) => {
        const saved = await store.savedSnapshot(id);
        return saved !== null && store.setThumbnailForHead(id, saved.head, thumbnail);
      },
      schedule: whenIdle,
      after,
      now: () => performance.now(),
      report: (error) => console.warn("[os-shell] no thumbnail of the document", error),
    });
    store.subscribe((change) => { if (change.revision !== null && change.id === open) made.saved(change.id, change.revision); });
    for (const type of INTERRUPTIONS) window.addEventListener(type, () => made.interrupted(), { capture: true, passive: true });
    window.addEventListener("pagehide", () => { if (open !== null) made.closing(open); });
    return made;
  })();

  const leaving = (): void => {
    if (open !== null) keeper?.closing(open);
  };
  return Object.freeze({
    shown(id: string): void {
      if (open !== id) leaving();
      open = id;
      if (typeof BroadcastChannel === "undefined") return;
      void start().catch((error: unknown) => { started = null; console.warn("[os-shell] thumbnails are unavailable", error); });
    },
    leaving,
  });
}
''')
try: os.remove(L+"🖼️thumbnail/🎨️paint/🟦️.ts"); os.rmdir(L+"🖼️thumbnail/🎨️paint")
except OSError as e: print(e)

H=E+"🖌️Paint2dHost/🟦️.tsx"
sub(H,"    onSessionReady(frameDemandingSessionV1(session, scheduler));\n    const measure","    onSessionReady(frameDemandingSessionV1(session, scheduler));\n    const withdraw = offerScreenPictureV1(() => { scheduler.paintNow(); return canvas; });\n    const measure") if "onSessionReady(frameDemandingSessionV1(session, scheduler));\n    const measure" in rd(H) else None
s=rd(H); assert "offerScreenPictureV1(()" in s
sub(H,"      disposed = true;\n      scheduler.dispose();","      disposed = true;\n      withdraw();\n      scheduler.dispose();")
s=rd(H); i=re.search(r"^import ",s,re.M).start(); wr(H,s[:i]+'import { offerScreenPictureV1 } from "../📚️DocumentLibrary/🖼️thumbnail/📺️screen/🟦️.ts";\n'+s[i:])

T=L+"🧪️tests/🧩️component/🖼️thumbnail/🟦️.tsx"
wr(T,'''/** 🧪️ A saved document gets a small picture of its screen: bounded, rare, only while idle, dropped when the person acts. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { createThumbnailKeeperV1, fittedV1, THUMBNAIL_POLICY_V1, type ThumbnailPortsV1 } from "../../../🖼️thumbnail/🟦️.ts";
import { offerScreenPictureV1, screenThumbnailV1 } from "../../../🖼️thumbnail/📺️screen/🟦️.ts";

const picture = new Uint8Array(8);
const settled = () => new Promise((resolve) => setTimeout(resolve, 0));

const keeping = (picturing: ThumbnailPortsV1["picture"] = async () => picture) => {
  let due: (() => void) | null = null, timer: Readonly<{ at: number; run: () => void }> | null = null, clock = 0;
  const ports = {
    picture: vi.fn<ThumbnailPortsV1["picture"]>(picturing),
    keep: vi.fn(async (_id: string, _thumbnail: Uint8Array) => true),
    schedule: (run: () => void) => { due = run; return () => { if (due === run) due = null; }; },
    after: (milliseconds: number, run: () => void) => { const own = { at: clock + milliseconds, run }; timer = own; return () => { if (timer === own) timer = null; }; },
    now: () => clock,
    report: vi.fn(),
  };
  const idle = async (): Promise<boolean> => {
    const run = due as (() => void) | null;
    due = null;
    run?.();
    await settled();
    return run !== null;
  };
  const pass = (milliseconds: number): void => {
    clock += milliseconds;
    const own = timer as Readonly<{ at: number; run: () => void }> | null;
    if (own !== null && own.at <= clock) { timer = null; own.run(); }
  };
  return { ports, keeper: createThumbnailKeeperV1(ports), idle, pass };
};

describe("createThumbnailKeeperV1", () => {
  it("does nothing until idle and takes the newest save once", async () => {
    const { ports, keeper, idle } = keeping();
    keeper.saved("a", 1);
    keeper.saved("a", 2);
    expect(ports.picture).not.toHaveBeenCalled();
    await idle();
    keeper.saved("a", 2);
    expect(await idle()).toBe(false);
    expect(ports.keep).toHaveBeenCalledTimes(1);
  });

  it("pictures one document at most once per interval", async () => {
    const { ports, keeper, idle, pass } = keeping();
    keeper.saved("a", 1);
    await idle();
    keeper.saved("a", 2);
    expect(await idle()).toBe(false);
    pass(THUMBNAIL_POLICY_V1.intervalMilliseconds - 1);
    expect(await idle()).toBe(false);
    pass(1);
    await idle();
    expect(ports.keep).toHaveBeenCalledTimes(2);
  });

  it("drops the picture in progress when the person acts and takes it later", async () => {
    const signals: AbortSignal[] = [];
    const { ports, keeper, idle } = keeping((_id, signal) => { signals.push(signal); return signals.length === 1 ? new Promise<Uint8Array>(() => {}) : Promise.resolve(picture); });
    keeper.saved("a", 1);
    await idle();
    keeper.interrupted();
    expect(signals[0]!.aborted).toBe(true);
    expect(ports.keep).not.toHaveBeenCalled();
    await idle();
    expect(ports.keep).toHaveBeenCalledTimes(1);
  });

  it("takes the last state on closing without waiting for the interval", async () => {
    const { ports, keeper, idle } = keeping();
    keeper.saved("a", 1);
    await idle();
    keeper.saved("a", 2);
    keeper.closing("a");
    expect(ports.picture).toHaveBeenCalledTimes(2);
    await settled();
    expect(ports.keep).toHaveBeenCalledTimes(2);
  });

  it("comes back while the save is unconfirmed", async () => {
    const answers = ["later" as const, picture];
    const { ports, keeper, idle } = keeping(async () => answers.shift()!);
    keeper.saved("a", 1);
    await idle();
    expect(ports.keep).not.toHaveBeenCalled();
    await idle();
    expect(ports.keep).toHaveBeenCalledTimes(1);
  });

  it("retries a failing picture a bounded number of times, then reports it", async () => {
    const { ports, keeper, idle } = keeping(async () => { throw new Error("no context"); });
    keeper.saved("a", 1);
    while (await idle());
    expect(ports.picture).toHaveBeenCalledTimes(THUMBNAIL_POLICY_V1.attempts);
    expect(ports.report).toHaveBeenCalledTimes(1);
  });

  it("does nothing after cancel", async () => {
    const { ports, keeper, idle } = keeping();
    keeper.saved("a", 1);
    keeper.cancel();
    expect(await idle()).toBe(false);
    expect(ports.picture).not.toHaveBeenCalled();
  });
});

describe("screenThumbnailV1", () => {
  afterEach(() => vi.unstubAllGlobals());

  it("never draws larger than the edge", () => {
    expect(fittedV1({ width: 4000, height: 2000 }, THUMBNAIL_POLICY_V1.edge)).toEqual({ width: 256, height: 128 });
    expect(fittedV1({ width: 100, height: 50 }, THUMBNAIL_POLICY_V1.edge)).toEqual({ width: 100, height: 50 });
  });

  it("copies the newest offered canvas before it answers and nothing without one", async () => {
    const drawn: unknown[] = [];
    vi.stubGlobal("document", { createElement: () => ({ width: 0, height: 0, getContext: () => ({ drawImage: (source: unknown) => drawn.push(source) }), toBlob: (done: (blob: Blob) => void) => done(new Blob([picture])) }) });
    expect(await screenThumbnailV1(new AbortController().signal)).toBeNull();
    const canvas = { width: 800, height: 600, isConnected: true } as HTMLCanvasElement;
    const withdraw = offerScreenPictureV1(() => canvas);
    const taken = screenThumbnailV1(new AbortController().signal);
    expect(drawn).toEqual([canvas]);
    expect(await taken).toEqual(picture);
    withdraw();
    expect(await screenThumbnailV1(new AbortController().signal)).toBeNull();
  });
});
''')
try: os.remove(L+"🧪️tests/🧫️fixtures/🖼️thumbnail/🔣️.json")
except OSError as e: print(e)
