/** 🧾 One checked write or removal in a private checkout capture. */
export type GuardedCheckoutChangeV1 = Readonly<{
  path: string;
  base: string | null;
  change: Readonly<{ kind: "delete" } |
    { kind: "write"; contents: Uint8Array; sha256: string; executable: boolean }>;
}>;

type CheckoutPatchV1 = {
  records: readonly GuardedCheckoutChangeV1[];
  stageDigest: string;
  baseDigest?: string;
};

type GuardedCheckoutCaptureV1 = Readonly<{
  snapshot: CheckoutSnapshotV1; baseDigest: string; stageDigest: string;
}>;

/** 🛡️ Captures checked stage contents and holds the exact generation through the callback. */
export async function withGuardedCheckoutSnapshotV1<T>(
  request: CheckoutSnapshotRequestV1, changes: readonly GuardedCheckoutChangeV1[],
  body: (capture: GuardedCheckoutCaptureV1) => Promise<T>,
): Promise<T> {
  const patch = freezeCheckoutPatchV1(request, changes);
  const guarded = { ...request, step: undefined, owner: undefined, fresh: true,
    readOnly: true, settle: false as const, churn: "stable" as const };
  return withCapturedCheckoutGenerationV1(guarded, async snapshot => {
    if (!patch.baseDigest) throw new Error("Guarded checkout did not capture a base");
    const result = await body(Object.freeze({ snapshot, baseDigest: patch.baseDigest, stageDigest: patch.stageDigest }));
    request.signal?.throwIfAborted();
    return result;
  }, patch);
}

/** 📥 Captures a guarded generation and registers process-lifetime custody for its caller. */
export async function captureGuardedCheckoutSnapshotV1(
  request: CheckoutSnapshotRequestV1, changes: readonly GuardedCheckoutChangeV1[],
): Promise<GuardedCheckoutCaptureV1> {
  const patch = freezeCheckoutPatchV1(request, changes);
  const snapshot = await captureCheckoutSnapshotOwnedV1(
    { ...request, step: undefined, owner: undefined, fresh: true, readOnly: true, settle: false, churn: "stable" },
    String(process.pid), () => {}, patch,
  );
  if (!patch.baseDigest) throw new Error("Guarded checkout did not capture a base");
  return Object.freeze({ snapshot, baseDigest: patch.baseDigest, stageDigest: patch.stageDigest });
}

/** 🧊 Copies guarded input bytes before asynchronous checkout observation. */
function freezeCheckoutPatchV1(
  request: CheckoutSnapshotRequestV1, changes: readonly GuardedCheckoutChangeV1[],
): CheckoutPatchV1 {
  request.signal?.throwIfAborted();
  const hashPattern = /^[a-f0-9]{64}$/u;
  const entries = new Set(request.entries ?? protocol.closureRootEntries);
  const refused = new Set([...protocol.excludeEverywhere, ...protocol.linkEverywhere, ...protocol.generatedOutputLinkDirectories]);
  const roots = new Set(protocol.excludeRootEntries);
  const names = new Set<string>();
  const alias = (path: string) => path.normalize("NFC").toLowerCase();
  const closure = request.closure?.map(path => posix(path).replace(/\/+$/u, ""));
  const records = changes.map(({ path, base, change }): GuardedCheckoutChangeV1 => {
    request.signal?.throwIfAborted();
    const parts = path.split("/");
    const key = alias(path);
    if (path.length > 256 || names.has(key) || !entries.has(parts[0]!) || roots.has(parts[0]!)
      || (closure && !closure.some(entry => path === entry || path.startsWith(entry + "/")))
      || parts.some(part => !part || refused.has(part) || /[\\:\u0000-\u001f<>"|?*]|[. ]$/u.test(part)
        || /^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])(?:\.|$)/iu.test(part)))
      throw new Error(`Invalid guarded checkout path: ${path}`);
    names.add(key);
    if (base !== null && !hashPattern.test(base)) throw new Error(`Invalid guarded checkout base: ${path}`);
    if (change.kind === "delete") {
      if (base === null) throw new Error(`Guarded checkout deletion needs a base: ${path}`);
      return { path, base, change: { kind: "delete" } };
    }
    const contents = Buffer.from(change.contents);
    if (typeof change.executable !== "boolean" || sha256Of(contents) !== change.sha256)
      throw new Error(`Guarded checkout payload changed: ${path}`);
    return { path, base, change: { kind: "write", contents, sha256: change.sha256, executable: change.executable } };
  }).sort((left, right) => compareUtf8PathsV1(left.path, right.path));
  const parents = new Map<string, string>();
  for (const { path } of records) {
    const parts = path.split("/");
    for (let count = 1; count < parts.length; count++) {
      const parent = parts.slice(0, count).join("/");
      const key = alias(parent);
      if (names.has(key) || (parents.has(key) && parents.get(key) !== parent))
        throw new Error(`Overlapping guarded checkout paths: ${path}`);
      parents.set(key, parent);
    }
  }
  const hash = createHash("sha256").update("semio.guarded-checkout.v1\n");
  for (const { path, base, change } of records)
    hash.update(JSON.stringify([path, base, change.kind,
      ...(change.kind === "write" ? [change.sha256, change.contents.byteLength, change.executable] : [])]) + "\n");
  return { records, stageDigest: hash.digest("hex") };
}

/** 🧱 Reconciles the patch with the copied base, then changes only owned scratch. */
async function applyCapturedCheckoutPatchV1(
  stage: string, origin: string, original: CheckoutRowTableV1, directories: string[],
  patch: CheckoutPatchV1, signal: AbortSignal,
): Promise<CheckoutRowTableV1> {
  const selected = new Map(patch.records.map(({ path }) => [path, -1]));
  for (let i = 0; i < original.length; i++) {
    signal.throwIfAborted();
    const name = original.pathAt(i);
    if (selected.has(name)) selected.set(name, i);
  }
  const knownDirectories = new Set(directories);
  const entryAt = (path: string) => lstat(path).catch(error => {
    if (error.code !== "ENOENT") throw error;
    return undefined;
  });
  for (const { path, base } of patch.records) {
    signal.throwIfAborted();
    const parts = path.split("/");
    const target = join(stage, ...parts);
    if (target.length > 256) throw new Error(`Guarded checkout path is too long: ${path}`);
    for (let index = 1; index < parts.length; index++) {
      const parent = join(stage, ...parts.slice(0, index));
      const existing = await entryAt(parent);
      if (existing && (!existing.isDirectory() || !knownDirectories.has(join(origin, ...parts.slice(0, index)))))
        throw new Error(`Invalid guarded checkout parent: ${path}`);
    }
    const selectedIndex = selected.get(path)!;
    const existing = await entryAt(target);
    if (base === null ? selectedIndex !== -1 || !!existing : selectedIndex === -1
      || !original.isFile(selectedIndex) || !existing?.isFile()
      || original.sha256At(selectedIndex) !== base || await hashFileV1(target, existing.size, signal) !== base)
      throw new Error(`Guarded checkout base does not match: ${path}`);
  }
  original.sort();
  const hash = createHash("sha256");
  for (const chunk of original.textChunks()) {
    signal.throwIfAborted();
    hash.update(chunk);
  }
  patch.baseDigest = hash.digest("hex");
  const table = new CheckoutRowTableV1();
  for (let i = 0; i < original.length; i++) {
    signal.throwIfAborted();
    const name = original.pathAt(i);
    if (selected.has(name)) continue;
    if (original.isFile(i)) table.addFile(name, original.sha256At(i), original.bytesAt(i), original.isExecutable(i));
    else table.addLink(name, original.targetAt(i)!);
  }
  for (const { path, base, change } of patch.records) {
    signal.throwIfAborted();
    const parts = path.split("/");
    const target = join(stage, ...parts);
    if (base !== null) await rm(target);
    if (change.kind === "delete") continue;
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, change.contents, { flag: "wx", signal });
    table.addFile(path, change.sha256, change.contents.byteLength, change.executable);
    for (let index = 1; index < parts.length; index++) {
      const parent = join(origin, ...parts.slice(0, index));
      if (!knownDirectories.has(parent)) { knownDirectories.add(parent); directories.push(parent); }
    }
  }
  if (table.length > protocol.maximumFiles) throw new Error("Guarded checkout has too many files");
  return table;
}
