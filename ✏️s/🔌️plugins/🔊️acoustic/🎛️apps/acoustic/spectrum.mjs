import { renderImpulseResponse } from "./audio.mjs";

/** 🎧️ Renders the room response once, then delegates the spectrum to a cancellable worker. */
export function createSpectrumController({
  onChange,
  render = renderImpulseResponse,
  workerFactory = () => new Worker(new URL("./spectrum.worker.js", import.meta.url), { type: "module" }),
} = {}) {
  let state = null;
  let active = null;

  function publish(value) {
    state = value;
    onChange?.(state);
  }

  function retire() {
    const job = active;
    active = null;
    job?.controller.abort();
    job?.worker?.terminate();
  }

  function finish(job, value) {
    if (active !== job) return;
    retire();
    publish(value);
  }

  async function start(pairs, bands, { heading = 0 } = {}) {
    retire();
    const job = { controller: new AbortController(), worker: null };
    active = job;
    publish({ status: "running", progress: 0 });
    try {
      const impulse = await render(pairs, bands, { heading, signal: job.controller.signal });
      if (active !== job) return;
      const left = impulse.getChannelData(0).slice();
      const right = impulse.getChannelData(1).slice();
      const worker = workerFactory();
      job.worker = worker;
      worker.onmessage = ({ data }) => {
        if (active !== job) return;
        if (data.type === "progress") publish({ status: "running", progress: data.progress });
        else if (data.type === "result") finish(job, { status: "complete", progress: 1, result: data.result });
        else finish(job, { status: "error", progress: 0 });
      };
      worker.onerror = () => finish(job, { status: "error", progress: 0 });
      worker.onmessageerror = worker.onerror;
      publish({ status: "running", progress: 0.25 });
      if (active === job) worker.postMessage({ left, right, sampleRate: impulse.sampleRate }, [left.buffer, right.buffer]);
    } catch {
      finish(job, { status: "error", progress: 0 });
    }
  }

  return {
    start,
    cancel() {
      if (active) finish(active, { status: "cancelled", progress: 0 });
    },
    clear() {
      retire();
      if (state !== null) publish(null);
    },
    value: () => state,
  };
}

/** 📊 Exports the stereo band response and its sample metadata for further analysis. */
export function frequencyResponseCsv({ sampleRate, resolutionHz, bands }) {
  const header = "frequency_hz,left_db_re_unity,right_db_re_unity,sample_rate_hz,fft_resolution_hz";
  const rows = bands.map(({ frequencyHz, leftDb, rightDb }) => [frequencyHz, leftDb, rightDb, sampleRate, resolutionHz].join(","));
  return [header, ...rows, ""].join("\r\n");
}
