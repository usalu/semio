export type StepRun = { scope: string; status: string; progress: string };
export type StepPreview = { progress: number; identity: string | null };

export function stepProgress(run: StepRun | null): number | null {
  const match = run?.progress.match(/(\d+)\s+(?:of|von)\s+\d+/u) ?? run?.progress.match(/^(\d+)(?:\s|$|%)/u);
  return match ? Number(match[1]) : null;
}

export function incompleteStepProgress(run: StepRun | null): number | null {
  const match = run?.progress.match(/(\d+)\s+(?:of|von)\s+(\d+)/u);
  return match && Number(match[1]) < Number(match[2]) ? Number(match[1]) : null;
}

export function pausedStepWitness(scope: string, before: StepRun | null, after: StepRun | null, held: StepRun | null): boolean {
  const previous = stepProgress(before), next = stepProgress(after);
  return !!before && !!after && !!held && [before, after, held].every(run => run.scope === scope && /^(Paused|Pausiert)/u.test(run.status))
    && previous !== null && next !== null && next > previous && held.progress === after.progress;
}

export function progressiveStepWitness(samples: readonly StepPreview[]): boolean {
  return samples.some((first, index) => first.identity !== null && samples.slice(index + 1).some(second => second.identity !== null && second.identity !== first.identity && second.progress > first.progress));
}
