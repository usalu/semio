const LANGUAGES = Object.freeze({ en: "eng", de: "deu" });
const MAX_BYTES = 16 * 1024 * 1024;
const MAX_PIXELS = 32 * 1024 * 1024;
const MAX_WORDS = 10000;
const abortError = () => Object.assign(new Error("Recognition cancelled"), { name: "AbortError" });

/** 🔎️ Creates one lazy, local, cancellable raster-to-word recognizer. */
export function createRecognizer({ baseUrl, origin = globalThis.location?.origin, createWorker = url => new Worker(url) }) {
  const base = new URL(baseUrl, origin);
  if (!origin || base.origin !== new URL(origin).origin || !base.pathname.endsWith("/") || base.search || base.hash || base.username || base.password) throw Error("OCR assets must use a same-origin directory");
  const local = path => new URL(path, base).href;
  let active = null;
  return Object.freeze({
    start(request, { onProgress = () => {} } = {}) {
      if (active) throw Error("Recognition is already active");
      const { id, revision, language, width, height, bytes } = request ?? {};
      if (typeof id !== "string" || !id || id.length > 128 || typeof revision !== "string" || !revision || revision.length > 256 || !Object.hasOwn(LANGUAGES, language) || !Number.isSafeInteger(width) || !Number.isSafeInteger(height) || width <= 0 || height <= 0 || width * height > MAX_PIXELS || !(bytes instanceof Uint8Array) || bytes.length === 0 || bytes.length > MAX_BYTES || typeof onProgress !== "function") throw Error("Invalid OCR request");
      const raster = bytes.slice();
      const worker = createWorker(local("node_modules/tesseract.js/dist/worker.min.js"));
      const token = { worker, cancelled: false, pending: null, serial: 0 };
      active = token;
      const finish = () => { worker.terminate(); if (active === token) active = null; };
      worker.onmessage = ({ data }) => {
        const pending = token.pending;
        if (token.cancelled || !pending || data?.workerId !== id || data?.jobId !== pending.jobId || data?.action !== pending.action) return;
        if (data.status === "progress") {
          const fraction = data.data?.progress;
          try { onProgress({ id, revision, stage: pending.action, fraction: Number.isFinite(fraction) && fraction >= 0 && fraction <= 1 ? fraction : null }); } catch {}
        } else if (data.status === "resolve" || data.status === "reject") {
          token.pending = null;
          if (data.status === "resolve") pending.resolve(data.data); else pending.reject(Error(String(data.data)));
        }
      };
      worker.onerror = event => { const pending = token.pending; token.pending = null; pending?.reject(Error(event.message || "OCR worker failed")); };
      const call = (action, payload, transfer = []) => new Promise((resolve, reject) => {
        if (token.cancelled) { reject(abortError()); return; }
        const jobId = String(++token.serial);
        token.pending = { action, jobId, resolve, reject };
        try { worker.postMessage({ workerId: id, jobId, action, payload }, transfer); }
        catch (error) { token.pending = null; reject(error); }
      });
      const result = (async () => {
        try {
          await call("load", { options: { lstmOnly: true, corePath: local("node_modules/tesseract.js-core"), logging: false } });
          await call("loadLanguage", { langs: LANGUAGES[language], options: { langPath: base.href, cacheMethod: "none", gzip: false, lstmOnly: true } });
          await call("initialize", { langs: LANGUAGES[language], oem: 1, config: {} });
          const data = await call("recognize", { image: raster, options: {}, output: { blocks: true } }, [raster.buffer]);
          if (token.cancelled || active !== token) throw abortError();
          const words = (data?.blocks ?? []).flatMap(block => block.paragraphs ?? []).flatMap(paragraph => paragraph.lines ?? []).flatMap(line => line.words ?? []).map(word => ({ text: word.text, confidence: word.confidence, box: [word.bbox?.x0, word.bbox?.y0, word.bbox?.x1, word.bbox?.y1] }));
          if (words.length > MAX_WORDS || words.some(word => { const [x0,y0,x1,y1] = word.box; return typeof word.text !== "string" || word.text.length > 4096 || !Number.isFinite(word.confidence) || word.confidence < 0 || word.confidence > 100 || !word.box.every(Number.isFinite) || !(0 <= x0 && x0 < x1 && x1 <= width && 0 <= y0 && y0 < y1 && y1 <= height); })) throw Error("Invalid OCR result");
          return { id, revision, language, width, height, words };
        } finally { finish(); }
      })();
      return Object.freeze({ result, cancel() {
        if (active !== token || token.cancelled) return false;
        token.cancelled = true;
        worker.terminate();
        const pending = token.pending; token.pending = null;
        pending?.reject(abortError());
        return true;
      } });
    },
  });
}
