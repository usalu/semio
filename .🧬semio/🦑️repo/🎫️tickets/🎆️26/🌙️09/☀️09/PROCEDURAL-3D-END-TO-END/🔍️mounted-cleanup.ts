/** 🧹️ Stops an owned tree and refuses the next phase until its observed processes have exited. */
import type { ChildProcess } from "node:child_process";
import { ownedRowsV1, readProcessTableV1, terminateOwnedChildTreeGracefullyV1, verifiedOwnedRowsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🪓️termination/🟦️.ts";

const pending = new WeakMap<ChildProcess, Promise<void>>();
export function stopMountedChild(child: ChildProcess): Promise<void> {
  const previous = pending.get(child);
  if (previous) return previous;
  const operation = (async () => {
    const snapshot = child.pid && child.exitCode === null && child.signalCode === null && process.platform !== "win32" ? ownedRowsV1(child.pid) : undefined;
    const unavailable = process.platform !== "win32" && child.pid && child.exitCode === null && child.signalCode === null && !snapshot;
    await terminateOwnedChildTreeGracefullyV1(child, { graceMilliseconds: 2000, pollMilliseconds: 100 });
    if (unavailable) throw Error("Cannot inspect owned process tree for cleanup");
    const deadline = Date.now() + 5000;
    while (true) {
      const table = snapshot ? readProcessTableV1() : undefined;
      if (snapshot && !table) throw Error("Cannot verify owned process cleanup");
      const alive = snapshot ? verifiedOwnedRowsV1(snapshot, table) : [];
      if (child.exitCode !== null || child.signalCode !== null || !child.pid) {
        if (!alive.length) return;
      }
      if (Date.now() >= deadline) throw Error("Owned process cleanup did not complete before deadline");
      await new Promise(resolve => setTimeout(resolve, 100));
    }
  })();
  pending.set(child, operation);
  return operation;
}

/** 👁️ Tracks the specific launched server, including failures before a checker starts. */
export function monitorMountedServer(child: ChildProcess) {
  let failure: string | undefined;
  const gone = new Promise<string>(resolve => {
    const report = (message: string) => { if (!failure) { failure = message; resolve(message); } };
    child.once("error", error => report("Owned server error: " + String(error)));
    child.once("exit", (code, signal) => report(`Owned server exited: ${signal ?? code}`));
    if (child.exitCode !== null || child.signalCode !== null) report(`Owned server exited: ${child.signalCode ?? child.exitCode}`);
  });
  return { gone, failure: () => failure ?? (child.exitCode !== null || child.signalCode !== null ? `Owned server exited: ${child.signalCode ?? child.exitCode}` : undefined) };
}

/** ⏱️ Stops a waiting checker immediately when its owned server exits. */
export async function waitMountedCheck(child: ChildProcess, server: ReturnType<typeof monitorMountedServer>, deadline: number, cancelled: Promise<void>) {
  let timer: ReturnType<typeof setTimeout>;
  const timeout = new Promise<never>((_, reject) => { timer = setTimeout(() => reject(Error("Acceptance deadline expired")), Math.max(1, deadline - Date.now())); });
  const exit = new Promise<number>((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", code => resolve(code ?? 1));
    if (child.exitCode !== null || child.signalCode !== null) resolve(child.exitCode ?? 1);
  });
  try {
    const code = await Promise.race([exit, timeout, cancelled.then(() => { throw Error("Acceptance cancelled"); }), server.gone.then(message => { throw Error(message); })]);
    if (server.failure()) throw Error(server.failure());
    if (code !== 0 || Date.now() >= deadline) throw Error("Acceptance child failed or expired");
  } finally {
    clearTimeout(timer!);
    await stopMountedChild(child);
  }
}
