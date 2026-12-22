import {mkdirSync, readFileSync, renameSync, rmSync, writeFileSync} from "node:fs";
import {join} from "node:path";
import {workerStatusLifecycleV1} from "../🟨️status.mjs";

/** 🔌️ What waiting for a sign of life needs from the machine: a sleep that honours the signal and an optional sink for progress lines. */
export type WorkerStatusLifePortsV1 = Readonly<{sleep: (milliseconds: number, signal?: AbortSignal) => Promise<void>; progress?: (text: Readonly<{en: string; de: string}>) => void}>;

/** 🚧️ The blocked states an install reports once per episode (`🧬️service.json#/$defs/episode`). */
export type WorkerStatusBlockedV1 = "host-missing" | "host-not-applicable" | "host-not-executable" | "host-not-first" | "consent-pending" | "start-hung";

/** 🗓️ The blocked state of an install, since when, and whether this result is the first report of it. */
export type WorkerStatusEpisodeV1 = Readonly<{state: WorkerStatusBlockedV1; sinceMs: number; first: boolean}>;

/** 🩺️ The verdict of one look at the life probe (`🧬️service.json#/$defs/life`). */
export type WorkerStatusLifeV1 = "alive" | "wait" | "failed" | "held" | "silent";

/** 👀️ One look at the life probe (`🧬️service.json#/$defs/lifeLook`). */
export type WorkerStatusLifeLookV1 = Readonly<{marked: boolean; loaded: boolean; running: boolean; exited: boolean; elapsedMilliseconds: number}>;

const notice = (en: string, de: string): Readonly<{en: string; de: string}> => ({en, de});

/** 💓️ The verdict of one look at the life probe: alive with its marker, failed when it is not loaded or ended without one, wait within `lifeMilliseconds`, then held while it still runs (consent-pending on macOS, start-hung where no consent can hold it) and silent when it never ran.
 * @see ../🧬️service.json `#/$defs/life`
 * @see ../🧪️life.json */
export function workerStatusLifeVerdictV1(look: WorkerStatusLifeLookV1, lifeMilliseconds: number = workerStatusLifecycleV1.lifeMilliseconds): WorkerStatusLifeV1 {
  if (look.marked) return "alive";
  if (!look.loaded || !look.running && look.exited) return "failed";
  if (look.elapsedMilliseconds < lifeMilliseconds) return "wait";
  return look.running ? "held" : "silent";
}

/** ⏳️ Looks at a life probe every poll interval of the lifecycle policy until its verdict is no longer `wait`, with an EN/DE progress line every `progressMilliseconds` and `signal` honoured between looks; shared by the launchd agent, the systemd unit and the scheduled task.
 * @see ../🧬️service.json `#/$defs/life` */
export async function awaitWorkerStatusLifeV1(ports: WorkerStatusLifePortsV1, look: (elapsedMilliseconds: number) => WorkerStatusLifeLookV1, signal?: AbortSignal): Promise<WorkerStatusLifeV1> {
  const {pollMilliseconds, lifeMilliseconds, progressMilliseconds} = workerStatusLifecycleV1;
  for (let elapsed = 0, told = -progressMilliseconds; ; elapsed += pollMilliseconds) {
    const verdict = workerStatusLifeVerdictV1(look(elapsed), lifeMilliseconds);
    if (verdict !== "wait") return verdict;
    if (elapsed - told >= progressMilliseconds) {
      told = elapsed;
      ports.progress?.(notice(`Waiting for the sign of life of the new worker status service: ${elapsed / 1000} s of at most ${lifeMilliseconds / 1000} s; the running service stays until then`, `Warten auf das Lebenszeichen des neuen Worker-Status-Dienstes: ${elapsed / 1000} s von höchstens ${lifeMilliseconds / 1000} s; der laufende Dienst bleibt bis dahin`));
    }
    await ports.sleep(pollMilliseconds, signal);
    signal?.throwIfAborted();
  }
}

/** 🗓️ Records the blocked `state` in `episode.json` of the service folder and tells whether this is its first report (`🧬️service.json#/$defs/episode`). */
export function workerStatusEpisodeV1(directory: string, state: WorkerStatusBlockedV1): WorkerStatusEpisodeV1 {
  const file = join(directory, "episode.json"), held = (() => {try {return JSON.parse(readFileSync(file, "utf8")) as {state?: unknown; sinceMs?: unknown};} catch {return undefined;}})();
  const first = held?.state !== state || typeof held.sinceMs !== "number", sinceMs = first ? Date.now() : held!.sinceMs as number;
  if (first) {
    mkdirSync(directory, {recursive: true});
    writeFileSync(`${file}.next`, `${JSON.stringify({version: 1, state, sinceMs})}\n`);
    renameSync(`${file}.next`, file);
  }
  return {state, sinceMs, first};
}

/** 🧹️ Ends the blocked episode once the service answers. */
export const clearWorkerStatusEpisodeV1 = (directory: string): void => rmSync(join(directory, "episode.json"), {force: true});

/** 🧊️ The EN/DE notice of a life probe that kept running without a sign of life where no consent can hold it (systemd, scheduled task): it was stopped and the running service stays. */
export const workerStatusStartHungNoticeV1 = (probe: string, trouble: string): Readonly<{en: string; de: string}> => notice(`The new worker status service (${probe}) kept running for ${workerStatusLifecycleV1.lifeMilliseconds / 1000} s without a sign of life; it was stopped and the running service stays: ${trouble}`, `Der neue Worker-Status-Dienst (${probe}) lief ${workerStatusLifecycleV1.lifeMilliseconds / 1000} s ohne Lebenszeichen; er wurde beendet und der laufende Dienst bleibt: ${trouble}`);
