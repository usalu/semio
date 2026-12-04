import type { PlaySelectionGraphV1 } from "../🟦️.ts";

/** 📜️ Changed paths of an edit journal or a `git status --porcelain=v1 -z` listing: one path per line (or per NUL record, rename sources dropped), blank lines skipped. */
export function parseChangedPathsV1(text: string, porcelain: boolean): readonly string[] {
  if (!porcelain) return text.split(/\r?\n/u).map(line => line.trim()).filter(line => line.length > 0);
  const records = text.split("\0").filter(record => record.length > 0), paths: string[] = [];
  for (let index = 0; index < records.length; index++) {
    const record = records[index]!;
    paths.push(record.slice(3));
    if (record[0] === "R" || record[0] === "C") index++;
  }
  return paths;
}

/** 🎯️ The per-lane activation target the play lane merge already unions into one receipt. */
export function activationTargetV1(lane: string): string {
  return `@semio-tech/framework-os-dev:activate-${lane}-react-prototype`;
}

export type ActivationRunV1 = { readonly started: readonly string[]; readonly failed: string | null; readonly cancelled: boolean };

/** 🚦️ Runs the activation targets with at most `parallelism` children at once; the first failure or a cancel starts nothing more and lets the running ones finish. */
export async function runActivationsV1(targets: readonly string[], run: (target: string) => Promise<number>, parallelism: number, cancelled: () => boolean): Promise<ActivationRunV1> {
  const started: string[] = [];
  let next = 0, failed: string | null = null;
  const worker = async (): Promise<void> => {
    while (failed === null && !cancelled() && next < targets.length) {
      const target = targets[next++]!;
      started.push(target);
      if (await run(target) !== 0) failed ??= target;
    }
  };
  await Promise.all(Array.from({ length: Math.max(1, Math.min(parallelism, targets.length)) }, worker));
  return { started, failed, cancelled: cancelled() };
}

/** 🧭️ The selection graph of the real play: pane variants with their component closures, and the owner root of every component. */
export function playSelectionGraphOfV1(panes: readonly { readonly variant: string; readonly components: readonly string[] }[], components: readonly { readonly id: string; readonly ownerRoot: string }[]): PlaySelectionGraphV1 {
  return { panes, components: components.map(component => ({ id: component.id, ownerRoot: component.ownerRoot.endsWith("/") ? component.ownerRoot : `${component.ownerRoot}/` })) };
}
