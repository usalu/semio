/** 🎯️ Resolves grouped component targets, including an explicitly cleared group. */
export function componentPreviewTargetsV1(selection: { readonly componentTransform?: { readonly instanceId: string; readonly vertexIds: readonly number[] }; readonly componentTransforms?: readonly { readonly instanceId: string; readonly vertexIds: readonly number[] }[] }) {
  return selection.componentTransforms ?? (selection.componentTransform ? [selection.componentTransform] : undefined);
}

/** 🤝️ Stages every member before synchronously publishing one complete component sample. */
export function createComponentPreviewGroupV1<Sample>(members: readonly { stage(sample: Sample): Generator<void, boolean, void>; canPresent(): boolean; present(): void; dispose(): void }[], current: () => boolean, published: () => void) {
  let pending: { sample: Sample } | null = null;
  let work: { sample: Sample; index: number; generator: Generator<void, boolean, void> | null } | null = null;
  let closed = false;
  const dispose = () => {
    if (closed) return;
    closed = true;
    work?.generator?.return(false);
    work = null;
    pending = null;
    for (const member of members) member.dispose();
  };
  return {
    submit(sample: Sample) { if (!closed) pending = { sample }; },
    step(budget: number, canContinue?: () => boolean): boolean {
      if (closed) return false;
      if (!current()) { dispose(); return false; }
      if (!work && pending) { work = { sample: pending.sample, index: 0, generator: null }; pending = null; }
      while (work && budget-- > 0 && (canContinue?.() ?? true)) {
        if (!current()) { dispose(); return false; }
        const member = members[work.index];
        if (!member) {
          if (!members.every(entry => entry.canPresent()) || !current()) { dispose(); return false; }
          for (const entry of members) entry.present();
          published();
          work = null;
          if (pending) { work = { sample: pending.sample, index: 0, generator: null }; pending = null; }
          continue;
        }
        work.generator ??= member.stage(work.sample);
        const result = work.generator.next();
        if (result.done) {
          if (!result.value) { dispose(); return false; }
          work.index += 1;
          work.generator = null;
        }
      }
      return work !== null || pending !== null;
    },
    dispose,
    get closed() { return closed; },
  };
}
