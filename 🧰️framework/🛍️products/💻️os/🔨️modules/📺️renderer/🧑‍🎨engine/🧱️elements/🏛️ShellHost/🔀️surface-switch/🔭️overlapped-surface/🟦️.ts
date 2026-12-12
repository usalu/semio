/** 🔭️ A successor surface prepared in the background while the predecessor stays interactive, committed at the end. */
export interface OverlappedSurfacePreparationV1<Archive,Surface> {
  readonly current: () => boolean;
  readonly capture: () => Promise<Archive>;
  readonly same: (before: Archive,after: Archive) => boolean;
  readonly create: () => Promise<Surface>;
  readonly restore: (surface: Surface,archive: Archive) => Promise<void>;
  /** 🔀️ Brings the successor up to the final archive: only the events the predecessor gained since the background restore. */
  readonly reconcile: (surface: Surface,archive: Archive) => Promise<void>;
  readonly attach: (surface: Surface) => Promise<void>;
  /** 🧹️ Rolls back tentative attachments and retires the unpublished successor. */
  readonly release: (surface: Surface) => Promise<void>;
}

/** 🔭️ The prepared successor: `commit` runs after the predecessor is quiet and sealed, `abort` retires it unpublished. */
export interface PreparedSurfaceV1<Surface> {
  readonly surface: Surface;
  readonly commit: () => Promise<Surface>;
  readonly abort: () => Promise<void>;
}

/** 🔭️ Captures, creates and restores while the predecessor stays live; a refusal anywhere releases the successor and keeps the predecessor. */
export async function prepareOverlappedSurfaceV1<Archive,Surface>(ports: OverlappedSurfacePreparationV1<Archive,Surface>): Promise<PreparedSurfaceV1<Surface>> {
  const requireCurrent = () => { if (!ports.current()) throw new Error("surface-document.predecessor-stale"); };
  requireCurrent();
  const first = await ports.capture();
  requireCurrent();
  const surface = await ports.create();
  let settled = false;
  const release = async (error: unknown): Promise<never> => {
    settled = true;
    try { await ports.release(surface); }
    catch (releaseError) { throw new AggregateError([error,releaseError],"surface-document.preparation-and-release-failed"); }
    throw error;
  };
  try {
    requireCurrent();
    await ports.restore(surface,first);
    requireCurrent();
  } catch (error) { return release(error); }
  return {
    surface,
    commit: async () => {
      if (settled) throw new Error("surface-document.prepared-settled");
      try {
        requireCurrent();
        const last = await ports.capture();
        requireCurrent();
        if (!ports.same(first,last)) await ports.reconcile(surface,last);
        requireCurrent();
        await ports.attach(surface);
        requireCurrent();
        settled = true;
        return surface;
      } catch (error) { return release(error); }
    },
    abort: async () => {
      if (settled) return;
      settled = true;
      await ports.release(surface);
    },
  };
}
