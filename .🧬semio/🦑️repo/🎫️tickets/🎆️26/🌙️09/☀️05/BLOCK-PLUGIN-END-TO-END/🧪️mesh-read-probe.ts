type MeshReadProbe = {
  armed: boolean;
  count: number;
  observed: string[];
  pending: "" | "reader" | "blob";
  nativeAbort: boolean;
  resume?: () => void;
};

declare global {
  interface Window { __meshReadProbe: MeshReadProbe }
}

/** 🛑 Hold the second read of a selected source without interfering with other reads. */
export function installMeshReadProbe(input: string | { fileName: string; exactResume: boolean }): void {
  const fileName = typeof input === "string" ? input : input.fileName;
  const exactResume = typeof input !== "string" && input.exactResume;
  const state = { armed: false, count: 0, observed: [] as string[], pending: "" as MeshReadProbe["pending"], nativeAbort: false, resume: undefined as undefined | (() => void) };
  window.__meshReadProbe = state;
  const selectedSlices = new WeakSet<Blob>();
  const isSelected = (blob: Blob) => blob instanceof File && blob.name === fileName;
  const remember = (kind: string, blob: Blob) => {
    if (state.armed && state.observed.length < 16 && (isSelected(blob) || selectedSlices.has(blob))) state.observed.push(`${kind}:${blob.size}`);
  };
  addEventListener("change", (event) => {
    const input = event.target;
    if (!(input instanceof HTMLInputElement)) return;
    for (const file of input.files ?? []) remember("selected", file);
  }, true);
  const slice = Blob.prototype.slice;
  Blob.prototype.slice = function (this: Blob, ...args: Parameters<Blob["slice"]>) {
    const chunk = slice.apply(this, args);
    if (state.armed && (isSelected(this) || selectedSlices.has(this))) selectedSlices.add(chunk);
    remember("slice", chunk);
    return chunk;
  };
  for (const method of ["readAsDataURL", "readAsText"] as const) {
    const original = FileReader.prototype[method];
    FileReader.prototype[method] = function (blob: Blob, encoding?: string) {
      remember(method, blob);
      return original.call(this, blob, encoding);
    };
  }
  const read = FileReader.prototype.readAsArrayBuffer;
  FileReader.prototype.readAsArrayBuffer = function (blob: Blob) {
    remember("reader", blob);
    if (!selectedSlices.has(blob) || ++state.count !== 2) return read.call(this, blob);
    state.pending = "reader";
    this.addEventListener("abort", () => { state.nativeAbort = true; }, { once: true });
    state.resume = () => read.call(this, exactResume ? blob : new Blob(Array.from({ length: 256 }, () => blob)));
  };
  const arrayBuffer = Blob.prototype.arrayBuffer;
  Blob.prototype.arrayBuffer = function (this: Blob) {
    remember("arrayBuffer", this);
    if (!selectedSlices.has(this) || ++state.count !== 2) return arrayBuffer.call(this);
    state.pending = "blob";
    return new Promise((resolve, reject) => {
      state.resume = () => { arrayBuffer.call(this).then(resolve, reject); };
    });
  };
}
