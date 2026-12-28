/** 🎁️ The samples a distribution declares ({@link ./🧬️schema/🔣️.json}): reading the manifest and fetching one sample's files on demand. */

export type SampleTextV1 = Readonly<{ en: string; de: string }>;
export type SampleFileV1 = Readonly<{ path: string; type: string; bytes: number }>;
export type SampleV1 = Readonly<{ id: string; action: string; enabled?: boolean; minutes?: number; title: SampleTextV1; detail: SampleTextV1; files: readonly SampleFileV1[] }>;

/** 🚪️ What a distribution hands the shell: its manifest and where each declared file is served. */
export type ShellSamplesPortV1 = Readonly<{ manifest: unknown; url: (path: string) => string | undefined }>;

const text = (value: unknown): boolean => {
  const entry = value as Partial<SampleTextV1> | null | undefined;
  return typeof entry?.en === "string" && entry.en !== "" && typeof entry.de === "string" && entry.de !== "";
};
const file = (value: unknown): boolean => {
  const entry = value as Partial<SampleFileV1> | null | undefined;
  return typeof entry?.path === "string" && /^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(entry.path) && typeof entry.type === "string" && Number.isInteger(entry.bytes) && entry.bytes! > 0;
};
const FIELDS = ["id", "action", "enabled", "minutes", "title", "detail", "files"];
const sample = (value: unknown): boolean => {
  const entry = value as Partial<Record<keyof SampleV1, unknown>> | null | undefined;
  return typeof entry?.id === "string" && entry.id !== "" && typeof entry.action === "string" && entry.action !== "" && text(entry.title) && text(entry.detail)
    && Array.isArray(entry.files) && entry.files.length > 0 && entry.files.every(file) && (entry.enabled === undefined || typeof entry.enabled === "boolean")
    && (entry.minutes === undefined || (Number.isInteger(entry.minutes) && (entry.minutes as number) > 0)) && Object.keys(entry).every((key) => FIELDS.includes(key));
};

/** 📜️ The samples a manifest offers, without those it switches off; a manifest that breaks the schema offers none. */
export function readSampleManifestV1(value: unknown): readonly SampleV1[] {
  const manifest = value as { version?: unknown; samples?: unknown } | null | undefined;
  return manifest?.version === 1 && Array.isArray(manifest.samples) && manifest.samples.every(sample) ? (manifest.samples as readonly SampleV1[]).filter((entry) => entry.enabled !== false) : [];
}

/** 📥️ Fetches one sample's files one after the other, reporting received bytes; aborting `signal` stops the transfer. */
export async function fetchSampleFilesV1(entry: SampleV1, url: ShellSamplesPortV1["url"], options: Readonly<{ signal: AbortSignal; progress: (received: number, total: number) => void; request?: typeof fetch }>): Promise<File[]> {
  const total = entry.files.reduce((sum, item) => sum + item.bytes, 0);
  const files: File[] = [];
  let received = 0;
  options.signal.throwIfAborted();
  options.progress(received, total);
  for (const item of entry.files) {
    options.signal.throwIfAborted();
    const address = url(item.path);
    if (address === undefined) throw new Error(`sample-file-missing: ${item.path}`);
    const response = await (options.request ?? fetch)(address, { signal: options.signal });
    if (!response.ok || response.body === null) throw new Error(`sample-file-refused: ${item.path} ${response.status}`);
    const reader = response.body.getReader();
    const chunks: Uint8Array<ArrayBuffer>[] = [];
    let size = 0;
    for (;;) {
      options.signal.throwIfAborted();
      const { done, value } = await reader.read();
      options.signal.throwIfAborted();
      if (done) break;
      chunks.push(value as Uint8Array<ArrayBuffer>);
      size += value.byteLength;
      options.progress(received + size, total);
    }
    if (size !== item.bytes) throw new Error(`sample-file-truncated: ${item.path} ${size}/${item.bytes}`);
    received += size;
    files.push(new File(chunks, item.path, { type: item.type }));
  }
  return files;
}

/** 🚦️ One window measure that tells the document holds something to work on: a choice that has items, a toggle that is released, or a control that is enabled. */
export type SampleWithdrawalV1 = Readonly<{ measure: string; holds: "items" | "released" | "enabled" }>;

type ShownMeasureV1 = Readonly<{ id?: string; items?: readonly unknown[]; pressed?: boolean; disabled?: boolean; children?: readonly ShownMeasureV1[] }>;

const HOLDS: Readonly<Record<SampleWithdrawalV1["holds"], (measure: ShownMeasureV1) => boolean>> = {
  items: (measure) => (measure.items?.length ?? 0) > 0,
  released: (measure) => measure.pressed === false,
  enabled: (measure) => measure.disabled !== true,
};

/** 🙈️ Whether any window shows a measure the manifest names as a sign of work: the offer has nothing to add then. */
export function sampleOfferWithdrawnV1(manifest: unknown, measuresByWindowId: Readonly<Record<string, readonly unknown[]>>): boolean {
  const signals = (manifest as { withdrawnWhen?: unknown } | null | undefined)?.withdrawnWhen;
  if (!Array.isArray(signals)) return false;
  const holding = (measure: ShownMeasureV1): boolean =>
    (signals as readonly SampleWithdrawalV1[]).some((signal) => signal.measure === measure.id && HOLDS[signal.holds]?.(measure) === true) || (measure.children?.some(holding) ?? false);
  return Object.values(measuresByWindowId).some((measures) => (measures as readonly ShownMeasureV1[]).some(holding));
}
