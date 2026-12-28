/** 📚️ The catalog of the archive: the manifest, one lazily loaded and validated document per category, and the rows the pages read.
 *
 * Each asset file is its own chunk, loaded when a page needs it: an asset page asks for its one asset ({@link CatalogStore.loadAsset}), a grid for its category. An asset with findings, or one the manifest plans but nobody
 * has authored, stays in its place as an unavailable row with the reason, and never stops the rest. Loading reports progress per asset, yields to the browser every eight assets and can be cancelled; a cancelled load leaves the
 * category idle so it can be retried. Once every category is loaded `validateManifest` checks the whole archive against every loaded document, including one with findings.
 *
 * The findings of an asset are an {@link AssetCheck}. A build ships them with the asset, so the row is settled at once: an asset with findings is unavailable. The development server computes them on a thread of its own
 * and streams them: the asset is offered immediately, its row says how far the check is (`check`), and findings that arrive stay beside the offered asset (`findings`), because the development server is where an author
 * judges the model the findings are about. A check whose reader left is withdrawn and asked again when a reader returns.
 *
 * Styles load beside the assets, from plain documents that need no findings: the style documents of the registry once ({@link CatalogStore.loadStyles}), and the renditions of an asset, one file per style it lists in the manifest ({@link CatalogStore.loadRenditions}), each its own chunk, loaded when a page needs it, with progress and cancellation like the assets.
 *
 * @see ../🔎️search/🟦️.ts — `Row`
 * @see ../../../../🗂️catalog/🔣️.json — the manifest
 */
import { firstViewSettled } from "../🏁️first-view/🟦️.ts";
import { deferPreloadRecovery, requirePreloadRecovery } from "../⚡️intent-preload/🟦️.ts";
import { useEffect, useRef, useState, useSyncExternalStore } from "react";
import { CATEGORIES, SCALE_DENOMINATORS, authoredScales, totalPowerW } from "@teaching/staffage";
import type { Asset, CategoryEntry, Revision, CategoryId, Issue, JobControl, Manifest, ManifestEntry, Slug, StyleDocument, StyleId, Text } from "@teaching/staffage";
import type { StaffageFindingsLine } from "../../🌐️vite/🟦️.ts";
import { namedPoses, type Row } from "../🔎️search/🟦️.ts";
import { renditionKey, type RenditionFile, type RenditionState, type StyleEntry } from "../🎭️styles/🟦️.ts";
import { unpackDocument, type PackedDocument } from "./🗜️payload/🟦️.ts";
import { currentValidator, loadValidator, verdicts } from "./🩺️verdicts/🟦️.ts";

/** 🗂️ The assets of one category folder, gathered from its one-file-per-asset documents. */
export type CategoryDocument = { readonly assets: readonly Asset[]; readonly revisions: Readonly<Record<Slug, Revision>> };

/** 🔌️ Where catalog documents come from; the app bundles them, tests inject their own. */
export interface CatalogSource {
  readonly manifest: (signal?: AbortSignal) => Promise<Manifest>;
  readonly category: (entry: CategoryEntry, signal?: AbortSignal) => Promise<CategoryDocument | null>;
  readonly asset?: (entry: CategoryEntry, id: Slug, signal?: AbortSignal) => Promise<{ readonly asset: Asset; readonly revision?: Revision } | null>;
  readonly warm?: (entry: CategoryEntry, id: Slug, signal: AbortSignal) => Promise<unknown>;
  readonly direct?: (entry: CategorySummary, id: Slug, signal: AbortSignal, model?: boolean) => Promise<{ readonly asset: Asset; readonly revision?: Revision; readonly entry?: ManifestEntry; readonly category?: CategoryEntry } | null>;
  readonly styles?: (signal?: AbortSignal) => Promise<readonly StyleEntry[]>;
  readonly rendition?: (entry: CategoryEntry, id: Slug, style: StyleId, signal?: AbortSignal) => Promise<RenditionFile | null>;
  readonly renditions?: () => Promise<ReadonlyMap<Slug, readonly StyleId[]>>;
}

type CategorySummary = Pick<CategoryEntry, "id" | "title" | "folder">;
const bootstrap = import.meta.glob<readonly CategorySummary[]>("../../../../🗂️catalog/🔣️.json", { query: "?staffage-bootstrap", import: "default", eager: true });
const manifests = import.meta.glob<PackedDocument>("../../../../🗂️catalog/🔣️.json", { query: "?staffage-manifest", import: "default" });
const styleDocuments = import.meta.glob<StyleDocument>("../../../../🗂️catalog/🎭️styles/*/🔣️.json", { import: "default" });
const DOCUMENTS_AT_ONCE = 6;

const styleReading = new Map<string, Promise<unknown>>();
const readOnce = <T>(documentsOf: Record<string, () => Promise<T>>, key: string, signal?: AbortSignal): Promise<T> => {
  signal?.throwIfAborted();
  let reading = styleReading.get(key) as Promise<T> | undefined;
  if (reading === undefined) {
    reading = documentsOf[key]!();
    styleReading.set(key, reading);
    reading.catch(() => styleReading.get(key) === reading && styleReading.delete(key));
  }
  return reading.then((document) => {
    signal?.throwIfAborted();
    return document;
  });
};

let readingManifest: Promise<Manifest> | undefined;

/** 📦️ The catalog bundled with the site: the manifest compressed, each asset file a chunk of its own, gathered per category folder. */
export const bundledCatalog: CatalogSource = {
  manifest: async () => readingManifest ??= manifests["../../../../🗂️catalog/🔣️.json"]!().then(unpackDocument<Manifest>).catch((error: unknown) => { readingManifest = undefined; throw error; }),
  category: async (entry, signal) => {
    const { documentsFor, readDocument } = await import("./📦️documents/🟦️.ts");
    signal?.throwIfAborted();
    const keys = [...(documentsFor(entry)?.values() ?? [])];
    if (keys.length === 0) return null;
    const loaded: { asset: Asset; revision: Revision }[] = [];
    for (let from = 0; from < keys.length; from += DOCUMENTS_AT_ONCE) loaded.push(...(await Promise.all(keys.slice(from, from + DOCUMENTS_AT_ONCE).map((key) => readDocument(key, signal)))));
    return { assets: loaded.map(({ asset }) => asset), revisions: Object.fromEntries(loaded.map(({ asset, revision }) => [asset.id, revision])) };
  },
  asset: async (entry, id, signal) => {
    const { documentsFor, readDocument } = await import("./📦️documents/🟦️.ts");
    signal?.throwIfAborted();
    const key = documentsFor(entry)?.get(id);
    return key === undefined ? null : readDocument(key, signal);
  },
  direct: async (entry, id, signal, model) => {
    if (model) {
      const { headFor, readIndexedDocument } = await import("./📦️documents/🧩️head/🟦️.ts");
      signal.throwIfAborted();
      const key = headFor(entry, id);
      return key === undefined ? null : readIndexedDocument(key, signal);
    }
    const { documentsFor, readDocument } = await import("./📦️documents/🟦️.ts");
    signal.throwIfAborted();
    const key = documentsFor(entry)?.get(id);
    return key === undefined ? null : readDocument(key, signal);
  },
  warm: async (entry, id, signal) => {
    const { documentsFor, readDocument } = await import("./📦️documents/🟦️.ts");
    signal.throwIfAborted();
    const key = documentsFor(entry)?.get(id);
    if (key !== undefined) await readDocument(key, signal, true);
  },
  styles: async (signal) => Promise.all(Object.keys(styleDocuments).sort().map(async (key) => (await readOnce(styleDocuments, key, signal)).style)),
  rendition: async (entry, id, style, signal) => {
    signal?.throwIfAborted();
    return (await import("./🎭️renditions/🟦️.ts")).readRendition(entry, id, style, signal);
  },
  renditions: async () => (await import("./🎭️renditions/🟦️.ts")).availableRenditions,
};

/** 🔄️ How far a category has come. */
export type CategoryProgress = { readonly state: "idle" | "loading" | "ready" | "failed"; readonly done: number; readonly total: number; readonly failure?: Text; readonly absent?: boolean };

/** 📸️ What the pages read. */
export type CatalogSnapshot = {
  readonly manifest: Manifest | null;
  readonly manifestState: "idle" | "loading" | "ready" | "failed";
  readonly categories: Readonly<Record<CategoryId, CategoryProgress>>;
  readonly rows: readonly Row[];
  readonly manifestIssues: readonly Issue[] | null;
  readonly styles: readonly StyleEntry[];
  readonly renditions: Readonly<Record<string, RenditionState>>;
};

const IDLE: CategoryProgress = { state: "idle", done: 0, total: 0 };
const initialCategories = (): Record<CategoryId, CategoryProgress> => Object.fromEntries(CATEGORIES.map((id) => [id, IDLE])) as Record<CategoryId, CategoryProgress>;
const tx = (en: string, de: string): Text => ({ en, de });
const isAbort = (error: unknown): boolean => error instanceof DOMException && error.name === "AbortError";

type SharedRun = { readonly controller: AbortController; readonly readers: Set<AbortSignal>; settled: boolean; promise: Promise<void> };
const share = (runs: Map<string, SharedRun>, key: string, signal: AbortSignal, work: (signal: AbortSignal, reader: () => AbortSignal) => Promise<void>): Promise<void> => {
  if (signal.aborted) return Promise.resolve();
  let run = runs.get(key);
  if (run === undefined || run.controller.signal.aborted) {
    const controller = new AbortController();
    run = { controller, readers: new Set(), settled: false, promise: Promise.resolve() };
    const current = run;
    runs.set(key, current);
    current.promise = Promise.resolve().then(() => work(controller.signal, () => current.readers.size === 1 ? current.readers.values().next().value! : controller.signal)).finally(() => {
      current.settled = true;
      if (runs.get(key) === current) runs.delete(key);
    });
  }
  const current = run;
  current.readers.add(signal);
  return new Promise((resolve, reject) => {
    let finished = false;
    const finish = (error?: unknown): void => {
      if (finished) return;
      finished = true;
      if (error === undefined) resolve(); else reject(error);
    };
    const cancel = (): void => {
      current.readers.delete(signal);
      if (current.readers.size === 0) {
        current.controller.abort();
        if (runs.get(key) === current) runs.delete(key);
      }
      finish();
    };
    signal.addEventListener("abort", cancel, { once: true });
    void current.promise.then(() => finish(), (error) => { signal.removeEventListener("abort", cancel); current.readers.delete(signal); finish(error); });
    if (signal.aborted) cancel();
  });
};


const yieldToBrowser = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));
const PROGRESS_STRIDE = 8;
const THREW: Issue = { path: "$", code: "validation-threw", message: tx("The check of this asset stopped before it finished.", "Die Prüfung dieses Assets brach vorzeitig ab.") };

/** 🩺️ How the findings of an asset are found: at once, or later while the asset is already offered. `control.signal` withdraws a later answer, `control.progress` hears how far its check is. */
export type AssetCheck = (asset: Asset, control?: JobControl) => readonly Issue[] | Promise<readonly Issue[]>;

/** 🚦️ How many findings streams are read at once, so the checks of a whole category never take the connections the assets themselves load over. */
export const FINDINGS_AT_ONCE = 2;

let streaming = 0;
const turns: (() => void)[] = [];

function takeTurn(signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    const leave = (): void => {
      turns.splice(turns.indexOf(turn), 1);
      reject(signal!.reason);
    };
    const turn = (): void => {
      signal?.removeEventListener("abort", leave);
      streaming += 1;
      resolve();
    };
    if (signal?.aborted) return reject(signal.reason);
    if (streaming < FINDINGS_AT_ONCE) return turn();
    turns.push(turn);
    signal?.addEventListener("abort", leave, { once: true });
  });
}

/** 📡️ Reads the findings the development server streams at `address`: every progress line is passed on, the findings line ends the stream; a `stale` line means the file changed after this module was served, so it has no findings of its own.
 * @see ../../🌐️vite/🟦️.ts — `StaffageFindingsLine` */
export async function streamedFindings(address: string, control: JobControl = {}): Promise<readonly Issue[]> {
  await firstViewSettled(control.signal);
  await takeTurn(control.signal);
  try {
    const response = await fetch(address, control.signal ? { signal: control.signal } : {});
    if (!response.ok || response.body === null) throw new Error(`The findings stream answered ${response.status}`);
    const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
    let rest = "";
    for (;;) {
      const { done, value } = await reader.read();
      const lines = (rest + (value ?? "")).split("\n");
      rest = lines.pop()!;
      for (const text of lines) {
        if (text === "") continue;
        const line = JSON.parse(text) as StaffageFindingsLine;
        if ("progress" in line) control.progress?.(...line.progress);
        else return "issues" in line ? line.issues : [];
      }
      if (done) throw new Error("The findings stream ended before its findings");
    }
  } finally {
    streaming -= 1;
    turns.shift()?.();
  }
}

/** 🩺️ The findings of a bundled asset: those its module carries, else those its module points to, else `validateAsset` here. */
export const checkBundledAsset: AssetCheck = (asset, control) => {
  const verdict = verdicts.get(asset) ?? currentValidator()?.validateAsset(asset);
  if (verdict === undefined) return loadValidator().then((loaded) => { control?.signal?.throwIfAborted(); return loaded.validateAsset(asset); });
  if (typeof verdict !== "string") {
    verdicts.set(asset, verdict);
    return verdict;
  }
  return streamedFindings(verdict, control).then((issues) => {
    verdicts.set(asset, issues);
    return issues;
  });
};

function entryOf(asset: Asset): ManifestEntry {
  return { id: asset.id, category: asset.category, title: asset.title, heightM: asset.dimensions.heightM, widthM: asset.dimensions.widthM, powerW: totalPowerW(asset), poses: namedPoses(asset).map((pose) => pose.id), clips: asset.clips.map((clip) => clip.id), representations: Object.fromEntries(SCALE_DENOMINATORS.map((denominator) => [`${denominator}`, asset.representations[`${denominator}`]!.status])) as ManifestEntry["representations"], symbols: asset.symbols.map((symbol) => symbol.id), styles: ["realistic"], analytics: [asset.thermal.regions.length > 0 ? "thermal" : null, asset.thermal.emitters.length > 0 ? "transport" : null, "structural"].filter((item): item is "thermal" | "transport" | "structural" => item !== null), exports: asset.exports, distinction: asset.summary, completion: asset.completion };
}

type Loaded = { readonly revisions: Readonly<Record<Slug, Revision>>; readonly assets: Map<Slug, Asset>; readonly allAssets: ReadonlyMap<Slug, Asset>; readonly invalid: Map<Slug, readonly Issue[]>; readonly known: ReadonlySet<Slug> };

/** 📶️ How far the check of an offered asset is; `total` is 0 until its first part is done. */
export type CheckProgress = NonNullable<Row["check"]>;

type Unchecked = { readonly asset: Asset; readonly category: CategoryId };

/** 🏪️ The catalog store: `loadManifest`, `loadCategory`, `loadAll`; read through {@link useCatalog}. */
export class CatalogStore {
  #snapshot: CatalogSnapshot = { manifest: null, manifestState: "idle", categories: initialCategories(), rows: [], manifestIssues: null, styles: [], renditions: {} };
  readonly #listeners = new Set<() => void>();
  readonly #loaded = new Map<CategoryId, Loaded>();
  readonly #individual = new Map<Slug, Row>();
  readonly #directRuns = new Map<string, SharedRun>();
  readonly #assetRuns = new Map<string, SharedRun>();
  readonly #directCategories = new Map<CategoryId, CategoryEntry>();
  readonly #running = new Map<CategoryId, { readonly promise: Promise<void>; readonly controller: AbortController; interested: number }>();
  #manifestRun: { controller: AbortController; interested: number; settled: boolean; promise: Promise<void> } | null = null;
  #renditionIndex: ReadonlyMap<Slug, readonly StyleId[]> | undefined;
  #renditionIndexError: Issue | undefined;
  #renditionIndexRequest: Promise<void> | undefined;
  #manifestCheck: Promise<void> | undefined;
  #manifestFindings: readonly Issue[] | undefined;
  #validationVersion = 0;
  readonly #source: CatalogSource;
  readonly #validate: AssetCheck;
  readonly #checks = new Map<Slug, CheckProgress>();
  readonly #unchecked = new Map<Slug, Unchecked>();
  readonly #readers = new Map<Slug, Map<AbortSignal, () => void>>();
  readonly #findings = new WeakMap<Asset, readonly Issue[]>();

  constructor(source: CatalogSource, validate: AssetCheck = checkBundledAsset) {
    this.#source = source;
    this.#validate = validate;
  }

  get bootstrapCategories(): readonly CategorySummary[] | undefined {
    return this.#source === bundledCatalog ? bootstrap["../../../../🗂️catalog/🔣️.json"] : undefined;
  }

  getSnapshot = (): CatalogSnapshot => this.#snapshot;

  subscribe = (listener: () => void): (() => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  asset(id: Slug): Asset | undefined {
    return this.#snapshot.rows.find((row) => row.entry.id === id)?.asset;
  }

  loadManifest(signal?: AbortSignal): Promise<void> {
    if (this.#snapshot.manifest !== null || signal?.aborted) return Promise.resolve();
    let run = this.#manifestRun;
    if (run === null || run.controller.signal.aborted) {
      const controller = new AbortController();
      run = { controller, interested: 0, settled: false, promise: Promise.resolve() };
      this.#manifestRun = run;
      const current = run;
      current.promise = Promise.resolve().then(async () => {
        try {
          controller.signal.throwIfAborted();
          const manifest = await this.#source.manifest(controller.signal);
          if (!controller.signal.aborted && this.#manifestRun === current) this.#set({ manifest, manifestState: "ready" });
        } catch (error) {
          if (this.#manifestRun === current) this.#set({ manifestState: isAbort(error) || controller.signal.aborted ? "idle" : "failed" });
        } finally {
          current.settled = true;
          if (this.#manifestRun === current) this.#manifestRun = null;
        }
      });
      this.#set({ manifestState: "loading" });
    }
    const current = run;
    current.interested++;
    return new Promise((resolve) => {
      let finished = false;
      const finish = (): void => {
        if (finished) return;
        finished = true;
        signal?.removeEventListener("abort", finish);
        current.interested--;
        if (current.interested === 0 && !current.settled) {
          current.controller.abort();
          if (this.#manifestRun === current) { this.#manifestRun = null; this.#set({ manifestState: "idle" }); }
        }
        resolve();
      };
      signal?.addEventListener("abort", finish, { once: true });
      void current.promise.then(finish, finish);
      if (signal?.aborted) finish();
    });
  }

  async loadCategory(id: CategoryId, control: JobControl = {}): Promise<void> {
    await this.loadManifest(control.signal);
    if (this.#snapshot.manifest === null) return;
    const current = this.#snapshot.categories[id];
    if (current.state === "ready") for (const [slug, unchecked] of [...this.#unchecked]) if (unchecked.category === id) this.#recheck(slug, control.signal);
    if (current.state === "ready" || current.state === "failed") return;
    let run = this.#running.get(id);
    if (run === undefined || run.controller.signal.aborted) {
      const controller = new AbortController();
      run = { controller, interested: 0, promise: this.#run(id, controller.signal, control.progress) };
      this.#running.set(id, run);
      const mine = run;
      void run.promise.finally(() => this.#running.get(id) === mine && this.#running.delete(id));
    }
    run.interested += 1;
    const started = run;
    const release = (): void => {
      started.interested -= 1;
      if (started.interested <= 0) started.controller.abort();
    };
    if (control.signal?.aborted) release();
    else control.signal?.addEventListener("abort", release, { once: true });
    await started.promise;
  }

  #stylesPromise: Promise<void> | null = null;
  readonly #renditionRuns = new Map<string, SharedRun>();

  /** 📖️ Loads the style documents of the registry once; a source without styles leaves them empty. */
  loadStyles(signal?: AbortSignal): Promise<void> {
    if (this.#source.styles === undefined) return Promise.resolve();
    this.#stylesPromise ??= this.#source.styles(signal).then(
      (styles) => this.#set({ styles }),
      (error) => {
        this.#stylesPromise = null;
        if (!isAbort(error)) this.#set({ styles: [] });
      },
    );
    return this.#stylesPromise;
  }

  /** 🎭️ Loads the renditions of an asset, one file per style its manifest row lists besides realistic, with progress (`control.progress`) and cancellation (`control.signal`); a cancelled rendition is forgotten so a later call loads it again. */
  async loadRenditions(entry: ManifestEntry, control: JobControl = {}, selected?: StyleId): Promise<void> {
    const category = this.#snapshot.manifest?.categories.find(({ id }) => id === entry.category) ?? this.#directCategories.get(entry.category);
    if (category === undefined) await this.loadManifest(control.signal);
    const resolvedCategory = category ?? this.#snapshot.manifest?.categories.find(({ id }) => id === entry.category);
    const read = this.#source.rendition;
    const signal = control.signal ?? new AbortController().signal;
    if (signal.aborted) return;
    const styles = entry.styles.filter((style) => style !== "realistic" && (selected === undefined || style === selected));
    let done = 0;
    await Promise.all(styles.map(async (style) => {
      const key = renditionKey(entry.id, style);
      const state = this.#snapshot.renditions[key]?.state;
      if (state !== "ready" && state !== "failed") {
        await share(this.#renditionRuns, key, signal, async (shared) => {
          if (shared.aborted) return;
          const finish = (result: RenditionState): void => {
            const current = this.#renditionRuns.get(key);
            if (current !== undefined && current.controller.signal !== shared) return;
            if (shared.aborted && this.#snapshot.renditions[key]?.state !== "loading") return;
            this.#rendition(key, shared.aborted ? null : result);
          };
          this.#rendition(key, { state: "loading" });
          try {
            const document = resolvedCategory === undefined || read === undefined ? null : await read(resolvedCategory, entry.id, style, shared);
            finish(document === null ? { state: "failed" } : { state: "ready", document });
          } catch {
            finish({ state: "failed" });
          }
        });
      }
      if (!signal.aborted) {
        done += 1;
        control.progress?.(done, styles.length, tx(style, style));
      }
    }));
  }

  /** 🔁️ Clears a failed rendition so an explicit retry can load it again. */
  retryRendition(id: Slug, style: StyleId): void {
    const key = renditionKey(id, style);
    if (this.#snapshot.renditions[key]?.state === "failed") this.#rendition(key, null);
  }

  #rendition(key: string, state: RenditionState | null): void {
    const renditions = { ...this.#snapshot.renditions };
    if (state === null) delete renditions[key];
    else renditions[key] = state;
    this.#set({ renditions });
  }

  readonly #previewQueue: (() => void)[] = [];
  #previewSlots = 4;

  /** 🚦️ Bound background preview work while leaving direct navigation independent of the queue. */
  async loadPreview(entry: ManifestEntry, signal: AbortSignal): Promise<void> {
    if (signal.aborted) return;
    if (this.#previewSlots > 0) this.#previewSlots--;
    else await new Promise<void>((resume) => this.#previewQueue.push(resume));
    try {
      if (!signal.aborted) await this.loadAsset(entry, signal);
    } finally {
      const next = this.#previewQueue.shift();
      if (next) next();
      else this.#previewSlots++;
    }
  }

  loadAsset(entry: ManifestEntry, signal: AbortSignal): Promise<void> {
    this.#follow(entry.id, signal);
    return share(this.#assetRuns, `${entry.category}/${entry.id}`, signal, (shared, reader) => this.#loadAsset(entry, shared, reader)).finally(() => this.#releaseReadersIfSettled(entry.id));
  }

  async #loadAsset(entry: ManifestEntry, signal: AbortSignal, reader: () => AbortSignal): Promise<void> {
    const direct = this.#individual.get(entry.id);
    if (direct !== undefined && direct.entry.category === entry.category && direct.status !== "failed") return this.#recheck(entry.id, reader());
    await this.loadManifest(signal);
    if (signal.aborted || this.#snapshot.manifest === null) return;
    if (this.#loaded.has(entry.category)) return this.#recheck(entry.id, reader());
    const category = this.#snapshot.manifest?.categories.find(({ id }) => id === entry.category);
    if (category === undefined || this.#source.asset === undefined) {
      if (this.#snapshot.categories[entry.category].state === "failed") await this.retryCategory(entry.category, { signal });
      else await this.loadCategory(entry.category, { signal });
      return;
    }
    const previous = this.#individual.get(entry.id);
    if (previous !== undefined && previous.status !== "failed") return this.#recheck(entry.id, reader());
    let row: Row;
    try {
      const loaded = await this.#source.asset(category, entry.id, signal);
      if (signal.aborted) return;
      if (loaded === null) row = { entry, status: "missing" };
      else {
        const { asset, revision } = loaded;
        if (asset.id !== entry.id || asset.category !== entry.category) throw new Error("Asset document does not match the requested entry");
        if (this.#validate === checkBundledAsset && !verdicts.has(asset)) await loadValidator();
        signal.throwIfAborted();
        const issues = this.#verdict(asset, entry.category, reader());
        row = issues === undefined || issues.length === 0 ? { entry, status: "ready", asset, revision } : { entry, status: "invalid", issues };
      }
    } catch (error) {
      if (signal.aborted) return;
      requirePreloadRecovery(error);
      row = { entry, status: "failed" };
    }
    if (this.#loaded.has(entry.category)) return;
    this.#individual.set(entry.id, row);
    this.#set({});
  }

  /** 🚀️ Opens an exact direct asset before the full manifest when its source supplies authoritative metadata. */
  loadDirect(categoryId: CategoryId, id: Slug, signal: AbortSignal, model = false, scale?: number): Promise<void> {
    this.#follow(id, signal);
    return share(this.#directRuns, `${categoryId}/${id}/${model}`, signal, (shared, reader) => this.#loadDirect(categoryId, id, shared, reader, model)).then(() => {
      const row = this.#individual.get(id);
      const asset = row?.asset;
      if (!signal.aborted && model && scale !== undefined && row?.status === "ready" && row.entry.category === categoryId && asset !== undefined && authoredScales(asset.volumes).includes(scale)) {
        void import("./🧩️parts/🧱️asset.ts").then(({ ensureAssetVolumes }) => ensureAssetVolumes(asset, [scale], { signal })).catch(() => {});
      }
    }).finally(() => this.#releaseReadersIfSettled(id));
  }

  async #loadDirect(categoryId: CategoryId, id: Slug, signal: AbortSignal, reader: () => AbortSignal, model: boolean): Promise<void> {
    if (signal.aborted) return;
    const previous = this.#individual.get(id);
    if (previous?.entry.category === categoryId && previous.status !== "failed") return this.#recheck(id, reader());
    const category = this.bootstrapCategories?.find((candidate) => candidate.id === categoryId);
    let settle: ReturnType<typeof deferPreloadRecovery>;
    try {
      if (category !== undefined && this.#source.direct !== undefined) {
        try {
          const document = await this.#source.direct(category, id, signal, model).catch((error: unknown) => {
            settle = deferPreloadRecovery(error);
            return null;
          });
          if (signal.aborted) return;
          if (document?.entry !== undefined && document.category !== undefined) {
            const { asset, entry, revision } = document;
            if (asset.id !== id || asset.category !== categoryId || entry.id !== id || entry.category !== categoryId || document.category.id !== categoryId || document.category.folder !== category.folder) throw new Error("Asset document does not match the requested entry");
            if (model && this.#validate !== checkBundledAsset) {
              const { ensureAssetVolumes } = await import("./🧩️parts/🧱️asset.ts");
              await ensureAssetVolumes(asset, authoredScales(asset.volumes), { signal });
            }
            if (this.#validate === checkBundledAsset && !verdicts.has(asset)) await loadValidator();
            signal.throwIfAborted();
            const issues = this.#verdict(asset, categoryId, reader());
            const row: Row = issues === undefined || issues.length === 0 ? { entry, status: "ready", asset, revision } : { entry, status: "invalid", issues };
            this.#directCategories.set(categoryId, document.category);
            this.#individual.set(id, row);
            this.#set({});
            return;
          }
        } catch (error) {
          if (signal.aborted) return;
          requirePreloadRecovery(error);
        }
      }
      await this.loadManifest(signal);
      if (signal.aborted) return;
      const entry = this.#snapshot.manifest?.entries.find((candidate) => candidate.id === id && candidate.category === categoryId);
      if (entry !== undefined) await this.loadAsset(entry, signal);
    } finally {
      if (settle) {
        const status = this.#snapshot.rows.find(({ entry }) => entry.id === id && entry.category === categoryId)?.status;
        settle(signal.aborted ? "cancelled" : status === "ready" || status === "invalid" ? "recovered" : "failed");
      }
    }
  }

  /** 🪶️ Warms the exact asset document while keeping rows and validation untouched. */
  async warmAsset(id: Slug, signal: AbortSignal, categoryId?: CategoryId): Promise<void> {
    if (signal.aborted || this.#source.warm === undefined || this.#individual.get(id)?.status === "ready") return;
    const bootstrapCategory = categoryId === undefined ? undefined : this.bootstrapCategories?.find((entry) => entry.id === categoryId);
    if (bootstrapCategory !== undefined) {
      const { documentsFor, readDocument } = await import("./📦️documents/🟦️.ts");
      signal.throwIfAborted();
      const key = documentsFor(bootstrapCategory)?.get(id);
      if (key !== undefined) await readDocument(key, signal, true);
      return;
    }
    const manifest = this.#snapshot.manifest;
    const entry = manifest?.entries.find((row) => row.id === id);
    const category = manifest?.categories.find((row) => row.id === entry?.category);
    if (category && !this.#loaded.has(category.id)) await this.#source.warm(category, id, signal);
  }

  retryCategory(id: CategoryId, control: JobControl = {}): Promise<void> {
    this.#category(id, IDLE);
    return this.loadCategory(id, control);
  }

  async loadAll(control: JobControl = {}): Promise<void> {
    await this.loadManifest(control.signal);
    const categories = this.#snapshot.manifest?.categories ?? [];
    for (const [index, { id }] of categories.entries()) {
      if (control.signal?.aborted) return;
      await this.loadCategory(id, control.signal ? { signal: control.signal } : {});
      control.progress?.(index + 1, categories.length, tx("Categories loaded", "Kategorien geladen"));
    }
    await this.#renditionIndexRequest;
    while (this.#manifestCheck !== undefined && !control.signal?.aborted) await this.#manifestCheck;
  }

  async #run(id: CategoryId, signal: AbortSignal, progress: JobControl["progress"]): Promise<void> {
    const manifest = this.#snapshot.manifest!;
    const entry = manifest.categories.find((category) => category.id === id);
    const planned = manifest.entries.filter((candidate) => candidate.category === id).length;
    if (entry === undefined) return this.#category(id, { state: "failed", done: 0, total: 0, failure: tx(`Category "${id}" is not in the manifest.`, `Kategorie "${id}" steht nicht im Manifest.`) });
    this.#category(id, { state: "loading", done: 0, total: planned });
    try {
      const document = await this.#source.category(entry, signal);
      signal.throwIfAborted();
      if (document !== null && (!Array.isArray(document.assets) || document.revisions === null || typeof document.revisions !== "object")) return this.#category(id, { state: "failed", done: 0, total: 0, failure: tx("The category file is malformed: it needs a list of assets and a record of revisions.", "Die Kategoriedatei ist fehlerhaft: sie braucht eine Liste der Assets und eine Zuordnung der Revisionen.") });
      if (document === null) {
        this.#validationVersion += 1;
        this.#manifestFindings = undefined;
        this.#loaded.set(id, { revisions: {}, assets: new Map(), allAssets: new Map(), invalid: new Map(), known: new Set() });
        return this.#category(id, { state: "ready", done: planned, total: planned, absent: true });
      }
      const assets = new Map<Slug, Asset>();
      const allAssets = new Map<Slug, Asset>();
      const invalid = new Map<Slug, readonly Issue[]>();
      const total = document.assets.length;
      if (this.#validate === checkBundledAsset && document.assets.some((asset) => !verdicts.has(asset))) await loadValidator();
      signal.throwIfAborted();
      for (const [index, asset] of document.assets.entries()) {
        if (index % PROGRESS_STRIDE === 0) await yieldToBrowser();
        signal.throwIfAborted();
        allAssets.set(asset.id, asset);
        let issues: readonly Issue[] | undefined;
        try {
          issues = this.#verdict(asset, id, signal);
        } catch (error) {
          issues = [THREW];
        }
        if (issues === undefined || issues.length === 0) assets.set(asset.id, asset);
        else invalid.set(asset.id, issues);
        progress?.(index + 1, total, asset.title);
        if ((index + 1) % PROGRESS_STRIDE === 0) this.#category(id, { state: "loading", done: index + 1, total }, false);
      }
      this.#validationVersion += 1;
      this.#manifestFindings = undefined;
      this.#loaded.set(id, { revisions: document.revisions, assets, allAssets, invalid, known: new Set(manifest.entries.map((candidate) => candidate.id)) });
      for (const [key, row] of this.#individual) if (row.entry.category === id) this.#individual.delete(key);
      this.#category(id, { state: "ready", done: total, total });
    } catch (error) {
      if (isAbort(error) || signal.aborted) return this.#running.get(id)?.controller.signal === signal || !this.#running.has(id) ? this.#category(id, IDLE) : undefined;
      this.#category(id, { state: "failed", done: 0, total: 0, failure: tx("The category file could not be read. Check the connection and try again.", "Die Kategoriedatei konnte nicht gelesen werden. Prüfen Sie die Verbindung und versuchen Sie es erneut.") });
    }
  }

  #follow(id: Slug, signal: AbortSignal): void {
    if (signal.aborted) return;
    let readers = this.#readers.get(id);
    if (readers === undefined) this.#readers.set(id, (readers = new Map()));
    if (readers.has(signal)) return;
    const leave = (): void => {
      readers!.delete(signal);
      if (readers!.size === 0 && this.#readers.get(id) === readers) this.#readers.delete(id);
    };
    readers.set(signal, leave);
    signal.addEventListener("abort", leave, { once: true });
    if (signal.aborted) leave();
  }

  #releaseReadersIfSettled(id: Slug): void {
    if (this.#checks.has(id) || this.#unchecked.has(id)) return;
    const readers = this.#readers.get(id);
    if (readers === undefined) return;
    for (const [signal, leave] of readers) signal.removeEventListener("abort", leave);
    this.#readers.delete(id);
  }

  #verdict(asset: Asset, category: CategoryId, signal: AbortSignal | undefined): readonly Issue[] | undefined {
    const check: { done: number; total: number; label?: Text } = { done: 0, total: 0 };
    const verdict = this.#validate(asset, {
      ...(signal === undefined ? {} : { signal }),
      progress: (done, total, label) => {
        if (this.#checks.get(asset.id) !== check) return;
        this.#checks.set(asset.id, Object.assign(check, { done, total, label }));
        this.#set({});
      },
    });
    if (!(verdict instanceof Promise)) return verdict;
    this.#checks.set(asset.id, check);
    this.#unchecked.delete(asset.id);
    void verdict.then((issues) => issues, () => (signal?.aborted ? null : [THREW])).then((issues) => {
      if (this.#checks.get(asset.id) !== check) return;
      this.#checks.delete(asset.id);
      if (issues === null) {
        this.#unchecked.set(asset.id, { asset, category });
        const reader = this.#readers.get(asset.id)?.keys().next().value as AbortSignal | undefined;
        if (reader !== undefined) this.#recheck(asset.id, reader);
      } else {
        if (issues.length > 0) this.#findings.set(asset, issues);
        this.#releaseReadersIfSettled(asset.id);
      }
      this.#set({});
    });
    return undefined;
  }

  #recheck(id: Slug, signal: AbortSignal | undefined): void {
    const unchecked = this.#unchecked.get(id);
    if (unchecked === undefined || signal?.aborted) return;
    this.#unchecked.delete(id);
    const issues = this.#verdict(unchecked.asset, unchecked.category, signal);
    if (issues !== undefined && issues.length > 0) this.#findings.set(unchecked.asset, issues);
    this.#set({});
  }

  #category(id: CategoryId, progress: CategoryProgress, rebuild = true): void {
    const categories = { ...this.#snapshot.categories, [id]: progress };
    if (!rebuild) {
      this.#snapshot = { ...this.#snapshot, categories };
      for (const listener of [...this.#listeners]) listener();
      return;
    }
    this.#set({ categories });
  }

  #set(patch: Partial<CatalogSnapshot>): void {
    const next = { ...this.#snapshot, ...patch };
    this.#snapshot = { ...next, rows: this.#rows(next), manifestIssues: this.#issues(next) };
    for (const listener of [...this.#listeners]) listener();
  }

  #rows(snapshot: CatalogSnapshot): readonly Row[] {
    if (snapshot.manifest === null) return [...this.#individual.values()].map((row) => {
      const check = this.#checks.get(row.entry.id);
      const findings = row.asset === undefined ? undefined : this.#findings.get(row.asset);
      return { ...row, ...(check === undefined ? {} : { check: { ...check } }), ...(findings === undefined ? {} : { findings }) };
    });
    const rows: Row[] = snapshot.manifest.entries.map((entry): Row => {
      const loaded = this.#loaded.get(entry.category);
      const progress = snapshot.categories[entry.category];
      const check = this.#checks.get(entry.id);
      const known = this.#individual.get(entry.id);
      const individual = known?.entry.category === entry.category ? known : undefined;
      const late = (asset: Asset | undefined): Pick<Row, "check" | "findings"> => {
        const findings = asset === undefined ? undefined : this.#findings.get(asset);
        return { ...(check === undefined ? {} : { check: { ...check } }), ...(findings === undefined ? {} : { findings }) };
      };
      if (loaded === undefined) return individual === undefined ? (progress.state === "failed" ? { entry, status: "failed" } : { entry, status: "pending" }) : individual.status === "ready" ? { ...individual, entry, ...late(individual.asset) } : { ...individual, entry };
      const asset = loaded.assets.get(entry.id);
      if (asset !== undefined) return { entry, status: "ready", asset, revision: loaded.revisions[entry.id], ...late(asset) };
      const issues = loaded.invalid.get(entry.id);
      return issues === undefined ? { entry, status: "missing" } : { entry, status: "invalid", issues };
    });
    for (const loaded of this.#loaded.values()) for (const asset of loaded.assets.values()) if (!loaded.known.has(asset.id)) rows.push({ entry: entryOf(asset), status: "ready", asset, revision: loaded.revisions[asset.id] });
    return rows;
  }

  #issues(snapshot: CatalogSnapshot): readonly Issue[] | null {
    if (snapshot.manifest === null || !snapshot.manifest.categories.every((category) => snapshot.categories[category.id].state === "ready")) return null;
    if (this.#source.renditions && this.#renditionIndex === undefined && this.#renditionIndexError === undefined) {
      this.#renditionIndexRequest ??= this.#source.renditions().then(
        (index) => { this.#renditionIndex = index; },
        () => { this.#renditionIndexError = { path: "$.entries", code: "rendition-index-unavailable", message: tx("The alternate styles index could not be loaded.", "Das Verzeichnis der alternativen Stile konnte nicht geladen werden.") }; },
      ).then(() => this.#set({}));
      return null;
    }
    if (this.#manifestFindings !== undefined) return this.#manifestFindings;
    if (this.#manifestCheck === undefined) {
      const version = this.#validationVersion;
      const manifest = snapshot.manifest;
      const authored: Asset[] = [];
      for (const loaded of this.#loaded.values()) for (const asset of loaded.allAssets.values()) authored.push(asset);
      this.#manifestCheck = loadValidator().then((loaded) => loaded.validateManifest(manifest, authored, this.#renditionIndex)).then(
        (issues) => { if (version === this.#validationVersion) this.#manifestFindings = this.#renditionIndexError ? [...issues, this.#renditionIndexError] : issues; },
        () => { if (version === this.#validationVersion) this.#manifestFindings = [THREW]; },
      ).then(() => { this.#manifestCheck = undefined; this.#set({}); });
    }
    return null;
  }
}

/** 🪝️ Subscribes a component to the catalog. */
export function useCatalog(store: CatalogStore): CatalogSnapshot {
  return useSyncExternalStore(store.subscribe, store.getSnapshot, store.getSnapshot);
}

/** 🏷️ The category entry of an id. */
export const categoryOf = (snapshot: CatalogSnapshot, id: CategoryId): CategoryEntry | undefined => snapshot.manifest?.categories.find((category) => category.id === id);

/** 📶️ How far the loading of the categories a view needs has come. */
export type AssetLoading = { readonly busy: boolean; readonly cancelled: boolean; readonly done: number; readonly total: number; readonly cancel: () => void; readonly retry: () => void };

/** 🧺 Load distinct members of the active view, sharing the bounded preview queue. */
export function useSelectedAssets(store: CatalogStore, wanted: boolean, ids: readonly string[]): AssetLoading {
  const { manifest, rows } = useCatalog(store);
  const selected = new Set(ids);
  const key = [...selected].join(",");
  const [cancelled, setCancelled] = useState(false);
  const [attempt, setAttempt] = useState(0);
  const controller = useRef<AbortController | null>(null);
  useEffect(() => setCancelled(false), [key]);
  useEffect(() => {
    if (!wanted || cancelled || !manifest || !key) return;
    const run = new AbortController();
    controller.current = run;
    const entries = new Map(manifest.entries.map((entry) => [entry.id, entry]));
    for (const id of key.split(",")) {
      const entry = entries.get(id);
      if (entry) void store.loadPreview(entry, run.signal);
    }
    return () => run.abort();
  }, [store, wanted, manifest, key, cancelled, attempt]);
  const members = rows.filter((row) => selected.has(row.entry.id));
  const pending = members.filter((row) => row.status === "pending").length;
  return {
    busy: wanted && !cancelled && pending > 0,
    cancelled: cancelled && pending > 0,
    total: members.length,
    done: members.length - pending,
    cancel: () => { controller.current?.abort(); setCancelled(true); },
    retry: () => { setCancelled(false); setAttempt((value) => value + 1); },
  };
}

/** 📥️ Loads the categories in `scope` (all by default) while `wanted`, with progress; `cancel` stops it and stays stopped until `retry` or until `resetKey` changes. */
export function useAssetLoading(store: CatalogStore, wanted: boolean, scope: readonly CategoryId[] | "all", resetKey = ""): AssetLoading {
  const snapshot = useCatalog(store);
  const [cancelled, setCancelled] = useState(false);
  const controller = useRef<AbortController | null>(null);
  const ids = scope === "all" ? (snapshot.manifest?.categories.map((category) => category.id) ?? []) : scope;
  const scopeKey = ids.join(",");
  useEffect(() => setCancelled(false), [resetKey]);
  useEffect(() => {
    if (!wanted || cancelled || scopeKey === "") return;
    const run = new AbortController();
    controller.current = run;
    void (async () => {
      for (const id of scopeKey.split(",") as CategoryId[]) {
        if (run.signal.aborted) return;
        await store.loadCategory(id, { signal: run.signal });
      }
    })();
    return () => run.abort();
  }, [store, wanted, cancelled, scopeKey]);
  const planned = (id: CategoryId): number => snapshot.manifest?.entries.filter((entry) => entry.category === id).length ?? 0;
  const progress = ids.map((id) => snapshot.categories[id]);
  const total = ids.reduce((sum, id, index) => sum + (progress[index]!.total || planned(id)), 0);
  const done = progress.reduce((sum, state, index) => sum + (state.state === "ready" ? (state.total || planned(ids[index]!)) : state.done), 0);
  const busy = wanted && !cancelled && progress.some((state) => state.state === "idle" || state.state === "loading");
  return { busy, cancelled: wanted && cancelled && progress.some((state) => state.state === "idle" || state.state === "loading"), done, total, cancel: () => { setCancelled(true); controller.current?.abort(); }, retry: () => setCancelled(false) };
}

/** 📶️ How far the loading of the style documents and the renditions of one asset has come. */
export type StyleLoading = { readonly busy: boolean; readonly cancelled: boolean; readonly done: number; readonly total: number; readonly cancel: () => void; readonly retry: () => void };

/** 🎭️ Loads only the chosen rendition and keeps cancellation and retry local to its viewer. */
export function useStyleLoading(store: CatalogStore, entry: ManifestEntry | undefined, selected: StyleId | undefined, registry: boolean): StyleLoading & { readonly failed: boolean } {
  const snapshot = useCatalog(store);
  const [cancelledKey, setCancelledKey] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const id = entry?.id;
  const key = id !== undefined && selected !== undefined && selected !== "realistic" && entry?.styles.includes(selected) ? renditionKey(id, selected) : null;
  const cancelled = key !== null && cancelledKey === key;
  const state = key === null ? undefined : snapshot.renditions[key]?.state;
  useEffect(() => { setCancelledKey(null); }, [key]);
  useEffect(() => { if (registry || key !== null) void store.loadStyles(); }, [store, registry, key]);
  useEffect(() => {
    if (entry === undefined || selected === undefined || key === null || cancelled) return;
    const run = new AbortController();
    void store.loadRenditions(entry, { signal: run.signal }, selected);
    return () => run.abort();
  }, [store, key, cancelled, attempt]);
  const pending = key !== null && (state === undefined || state === "loading");
  return {
    busy: pending && !cancelled,
    cancelled: pending && cancelled,
    failed: state === "failed",
    done: key !== null && !pending ? 1 : 0,
    total: key === null ? 0 : 1,
    cancel: () => setCancelledKey(key),
    retry: () => {
      if (id !== undefined && selected !== undefined) store.retryRendition(id, selected);
      setCancelledKey(null);
      setAttempt((value) => value + 1);
    },
  };
}

/** 🎭️ Loads the selected style for placed assets in bounded groups, with progress and cancellation. */
export function usePlacedStyleLoading(store: CatalogStore, entries: readonly ManifestEntry[], style: StyleId | undefined): StyleLoading {
  const snapshot = useCatalog(store);
  const [cancelled, setCancelled] = useState(false);
  const controller = useRef<AbortController | null>(null);
  const selected = style ?? "realistic";
  const wanted = selected !== "realistic";
  const candidates = entries.filter((entry) => wanted && entry.styles.includes(selected));
  const keys = candidates.map((entry) => renditionKey(entry.id, selected));
  const scope = keys.join(",");
  useEffect(() => setCancelled(false), [scope]);
  useEffect(() => void store.loadStyles(), [store]);
  useEffect(() => {
    if (!wanted || cancelled || candidates.length === 0) return;
    const run = new AbortController();
    controller.current = run;
    void (async () => {
      for (let from = 0; from < candidates.length && !run.signal.aborted; from += 4) {
        await Promise.all(candidates.slice(from, from + 4).map((entry) => store.loadRenditions(entry, { signal: run.signal }, selected)));
      }
    })();
    return () => run.abort();
  }, [store, scope, selected, cancelled]);
  const states = keys.map((key) => snapshot.renditions[key]);
  const pending = states.some((state) => state === undefined || state.state === "loading");
  return { busy: wanted && !cancelled && pending, cancelled: wanted && cancelled && pending, done: states.filter((state) => state !== undefined && state.state !== "loading").length, total: keys.length, cancel: () => { setCancelled(true); controller.current?.abort(); }, retry: () => setCancelled(false) };
}
