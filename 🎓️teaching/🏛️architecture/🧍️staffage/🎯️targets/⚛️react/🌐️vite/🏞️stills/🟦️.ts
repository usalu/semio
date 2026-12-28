/** 🏞️ Stills of assets, drawn once per asset revision and drawing code, on a thread of their own and kept on disk: the development server serves them as `<base>staffage-stills/<category>/<id>/<viewpoint>-<view>.svg`, a build emits the same files. A card shows its still without the asset.
 * @see ./🧵️worker/🟦️.ts — the thread
 * @see ../../🔨️modules/🖼️previews/🏞️stills/🟦️.tsx — the reader */
// #region 🔌️Adapters
import { createHash } from "node:crypto";
import { mkdir, readFile, readdir, stat, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { Worker } from "node:worker_threads";
import type { OwnedBuildPlugin } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/📦️packages/🟦️typescript/🛠️build-tooling/🟦️.ts";
// #endregion 🔌️Adapters
import type { Manifest } from "../../../../🧬️schema/🟦️.ts";
import type { StillAnswer, StillQuestion } from "./🧵️worker/🟦️.ts";

/** 🛣️ The folder under the site's base the stills are served and emitted in. */
export const STAFFAGE_STILLS_ROUTE = "staffage-stills/";

/** 🗂️ The categories whose cards are stills. */
export const STILL_CATEGORIES: readonly string[] = ["houses"];

type Still = Pick<StillQuestion, "viewpoint" | "view"> & { readonly category: string; readonly asset: string };

const STILL = /^([a-z]+)\/([a-z0-9]+(?:-[a-z0-9]+)*)\/(elevation|axonometric)-(light-solid|dark-solid)\.svg$/u;
const staffage = resolve(import.meta.dirname, "../../../..");

/** 🔎️ The still a path under the route names, or nothing. */
export function stillOfPath(path: string): Still | undefined {
  const match = STILL.exec(path);
  return match === null ? undefined : { category: match[1]!, asset: match[2]!, viewpoint: match[3] as Still["viewpoint"], view: match[4] as Still["view"] };
}

async function newest(folder: string): Promise<number> {
  const times = await Promise.all((await readdir(folder, { withFileTypes: true })).map(async (item) => (item.isDirectory() ? newest(join(folder, item.name)) : (await stat(join(folder, item.name))).mtimeMs)));
  return Math.max(0, ...times);
}

type Job = { readonly question: StillQuestion; readonly done: PromiseWithResolvers<string> };

/** 🎨️ Draws stills one after another, plain elevations before axonometric ones, and keeps them in `folder`. */
export class StaffageStills {
  readonly #queue: Job[] = [];
  readonly #asked = new Map<string, Promise<string>>();
  #worker: Worker | null = null;
  #running: Job | null = null;
  #stamp: Promise<number> | null = null;
  #next = 0;
  readonly folder: string;
  readonly catalog: string;

  constructor(folder: string, catalog: string = resolve(staffage, "🗂️catalog")) {
    this.folder = folder;
    this.catalog = catalog;
  }

  /** 🔖️ The key of a still and the text it is drawn from. */
  async keyOf(still: Still): Promise<{ readonly key: string; readonly text: string }> {
    const manifest = JSON.parse(await readFile(join(this.catalog, "🔣️.json"), "utf8")) as Manifest;
    const folder = manifest.categories.find(({ id }) => id === still.category)?.folder;
    if (folder === undefined) throw new Error(`Unknown category ${still.category}`);
    const text = await readFile(join(this.catalog, folder, still.asset, "🔣️.json"), "utf8");
    this.#stamp ??= newest(resolve(staffage, "🔨️modules"));
    const key = createHash("sha256").update(`${await this.#stamp}:${still.view}:${still.viewpoint}:`).update(text).digest("hex");
    return { key, text };
  }

  /** 🏞️ The still of the latest drawing: from disk when its key matches, else drawn. With `stale`, an older drawing on disk is answered at once, under its own key, while the new one is drawn behind it. */
  async still(still: Still, stale = false): Promise<{ readonly key: string; readonly svg: string }> {
    const { key, text } = await this.keyOf(still);
    const file = join(this.folder, `${still.category}.${still.asset}.${still.viewpoint}-${still.view}`);
    const kept = await Promise.all([readFile(`${file}.key`, "utf8"), readFile(`${file}.svg`, "utf8")]).catch(() => undefined);
    if (kept?.[0] === key) return { key, svg: kept[1] };
    const drawn = this.#draw(still, key, text, file);
    if (kept === undefined || !stale) return { key, svg: await drawn };
    void drawn.catch(() => undefined);
    return { key: kept[0], svg: kept[1] };
  }

  #draw(still: Still, key: string, text: string, file: string): Promise<string> {
    let asked = this.#asked.get(key);
    if (asked === undefined) {
      asked = (async () => {
        const done = Promise.withResolvers<string>();
        const job: Job = { question: { id: this.#next++, text, viewpoint: still.viewpoint, view: still.view }, done };
        const first = still.viewpoint === "elevation" ? this.#queue.findIndex((other) => other.question.viewpoint !== "elevation") : -1;
        this.#queue.splice(first < 0 ? this.#queue.length : first, 0, job);
        this.#pump();
        const svg = await done.promise;
        await mkdir(this.folder, { recursive: true });
        await writeFile(`${file}.svg`, svg);
        await writeFile(`${file}.key`, key);
        return svg;
      })();
      this.#asked.set(key, asked);
      void asked.catch(() => undefined).finally(() => this.#asked.delete(key));
    }
    return asked;
  }

  /** ♻️ The drawing code changed: a fresh thread and fresh keys, and what waits is drawn by them. */
  renew(): void {
    if (this.#running !== null) this.#queue.unshift(this.#running);
    this.#running = null;
    this.#stamp = null;
    void this.#worker?.terminate();
    this.#worker = null;
    this.#pump();
  }

  /** 🚪️ Ends the drawing thread and forgets what waits for it. */
  close(): void {
    const withdrawn = new Error("The still was withdrawn.");
    for (const job of this.#queue.splice(0)) job.done.reject(withdrawn);
    this.#running?.done.reject(withdrawn);
    this.#running = null;
    this.#stamp = null;
    const worker = this.#worker;
    this.#worker = null;
    void worker?.terminate();
  }

  #pump(): void {
    if (this.#running !== null) return;
    const job = this.#queue.shift();
    if (job === undefined) {
      this.#worker?.unref();
      return;
    }
    this.#running = job;
    this.#worker ??= this.#spawn();
    this.#worker.ref();
    this.#worker.postMessage(job.question);
  }

  #spawn(): Worker {
    const execArgv = "bun" in process.versions ? [] : ["--experimental-transform-types", "--disable-warning=ExperimentalWarning"];
    const worker = new Worker(resolve(import.meta.dirname, "🧵️worker", "🟦️.ts"), { execArgv });
    worker.on("message", (answer: StillAnswer) => {
      const job = this.#running;
      if (job === null || answer.id !== job.question.id) return;
      this.#running = null;
      if ("svg" in answer) job.done.resolve(answer.svg);
      else job.done.reject(new Error(answer.error));
      this.#pump();
    });
    worker.on("error", (error) => {
      this.#running?.done.reject(error);
      this.#running = null;
      this.#worker = null;
      this.#pump();
    });
    return worker;
  }
}

/** 🧩️ Vite: serves the stills in development and emits them into a build. */
export function staffageStillVitePlugin(): OwnedBuildPlugin {
  let stills: StaffageStills | undefined;
  return {
    name: "staffage-stills",
    configResolved(config) {
      stills = new StaffageStills(join((config as { readonly cacheDir?: string }).cacheDir ?? join(config.root, "node_modules/.cache"), "staffage-stills"));
    },
    configureServer(server) {
      const prefix = `${server.config.base}${STAFFAGE_STILLS_ROUTE}`;
      server.httpServer?.once("close", () => stills!.close());
      server.watcher.on("change", (file) => void (file.endsWith(".ts") && file.startsWith(resolve(staffage, "🔨️modules")) && stills!.renew()));
      server.middlewares.use((request, response, next) => {
        const url = (request.url ?? "").split("?")[0]!;
        const still = url.startsWith(prefix) ? stillOfPath(url.slice(prefix.length)) : undefined;
        if (still === undefined) return next();
        void (async () => {
          const { key, svg } = await stills!.still(still, true);
          response.setHeader("cache-control", "no-cache");
          response.setHeader("etag", `"${key}"`);
          if (request.headers["if-none-match"] === `"${key}"`) {
            response.statusCode = 304;
            return void response.end();
          }
          response.setHeader("content-type", "image/svg+xml; charset=utf-8");
          response.end(svg);
        })().catch(() => {
          response.statusCode = 404;
          response.end();
        });
      });
    },
    generateBundle: {
      async handler(this: unknown) {
        const bundle = this as { emitFile(file: { readonly type: "asset"; readonly fileName: string; readonly source: string }): void };
        const manifest = JSON.parse(await readFile(join(stills!.catalog, "🔣️.json"), "utf8")) as Manifest;
        for (const { category, id } of manifest.entries.filter((entry) => STILL_CATEGORIES.includes(entry.category))) {
          for (const viewpoint of ["elevation", "axonometric"] as const) {
            for (const view of ["light-solid", "dark-solid"] as const) {
              const { svg } = await stills!.still({ category, asset: id, viewpoint, view });
              bundle.emitFile({ type: "asset", fileName: `${STAFFAGE_STILLS_ROUTE}${category}/${id}/${viewpoint}-${view}.svg`, source: svg });
            }
          }
        }
        stills!.close();
      },
    },
  };
}
