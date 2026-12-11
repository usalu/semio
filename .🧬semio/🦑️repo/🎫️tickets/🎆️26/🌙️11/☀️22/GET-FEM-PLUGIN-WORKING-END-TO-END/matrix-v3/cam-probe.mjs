/** ⏱️ In-page camera latency probe: input event time, first large-canvas paint submit and the next animation frame, read without screenshots. */

/** 🧪 Runs in the page via `addInitScript`: arms on demand, never keeps a frame loop alive on its own. */
export function installCamProbe() {
  if (window.__cam) return;
  const now = () => performance.now(), MIN = 200 * 200, P = window.__cam = { armed: false, input: null, paint: null, frame: null, watching: false, frames: [], long: [], scripts: [], hasLoaf: false };
  const INPUTS = ["wheel", "pointerdown", "pointermove", "pointerup", "keydown"];
  for (const type of INPUTS) addEventListener(type, e => { if (P.armed && P.input === null) P.input = e.timeStamp; }, true);
  const mark = canvas => {
    if (P.armed && P.input !== null && P.paint === null && canvas.width * canvas.height >= MIN) { P.paint = now(); requestAnimationFrame(() => { P.frame = now(); }); }
  };
  for (const C of [window.WebGLRenderingContext, window.WebGL2RenderingContext].filter(Boolean)) for (const name of ["drawElements", "drawArrays", "drawElementsInstanced", "drawArraysInstanced", "drawRangeElements"]) {
    const f = C.prototype[name]; if (!f) continue;
    C.prototype[name] = function (...a) { mark(this.canvas); return f.apply(this, a); };
  }
  for (const name of ["fillRect", "stroke", "fill", "drawImage", "fillText"]) {
    const f = CanvasRenderingContext2D.prototype[name];
    CanvasRenderingContext2D.prototype[name] = function (...a) { mark(this.canvas); return f.apply(this, a); };
  }
  P.turns = 0;
  const post = Worker.prototype.postMessage;
  Worker.prototype.postMessage = function (m, ...a) { if (m && m.kind === "turn") P.turns += 1; return post.call(this, m, ...a); };
  new PerformanceObserver(l => { for (const e of l.getEntries()) if (P.watching) P.long.push(e.duration); }).observe({ entryTypes: ["longtask"] });
  try { new PerformanceObserver(l => { for (const e of l.getEntries()) if (P.watching) P.scripts.push(e.scripts.reduce((t, k) => t + k.duration, 0)); }).observe({ type: "long-animation-frame", buffered: false }); P.hasLoaf = true; } catch {}
  const tick = () => { if (!P.watching) return; P.frames.push(now()); requestAnimationFrame(tick); };
  P.arm = () => { P.armed = true; P.input = P.paint = P.frame = null; };
  P.disarm = () => { P.armed = false; };
  P.watch = on => { P.watching = on; if (on) { P.frames = []; P.long = []; P.scripts = []; requestAnimationFrame(tick); } };
  P.read = () => ({ input: P.input, paint: P.paint, frame: P.frame });
  P.stats = () => {
    const gaps = P.frames.slice(1).map((t, i) => t - P.frames[i]).sort((a, b) => a - b);
    return { frames: P.frames.length, p50: gaps[Math.floor(gaps.length / 2)] ?? 0, p95: gaps[Math.floor(gaps.length * 0.95)] ?? 0, max: gaps.at(-1) ?? 0, longTasks: P.long.length, longest: Math.max(0, ...P.long), appLongest: P.hasLoaf ? Math.max(0, ...P.scripts) : Math.max(0, ...P.long) };
  };
}

/** 🧮️ Latency of one armed read: input to the first large-canvas draw (what the app controls) and to the animation frame after it (also carries the browser's own commit and, headless, the software GL stall), in ms, or null while no paint was seen. */
export function camLatency(read) {
  if (read.input === null || read.paint === null || read.frame === null) return null;
  return { submitMs: Math.max(0, read.paint - read.input), frameMs: Math.max(0, read.frame - read.input) };
}

/** 🔭️ The zoom ratios between two structure measurements (spread, bbox diagonal, square root of the pixel coverage), ordered from the one nearest 1 to the one farthest from 1.
 * A single one saturates once the structure fills or leaves the clip, so the effect is judged by the farthest and the return by the middle one. */
export function zoomRatios(a, b) {
  const rs = [];
  if (a?.rms > 0 && b?.rms > 0) rs.push(b.rms / a.rms);
  if (a?.bbox && b?.bbox) { const d = k => Math.hypot(k.bbox[2] - k.bbox[0], k.bbox[3] - k.bbox[1]); if (d(a) > 0 && d(b) > 0) rs.push(d(b) / d(a)); }
  if (a?.n > 0 && b?.n > 0) rs.push(Math.sqrt(b.n / a.n));
  return rs.sort((x, y) => Math.abs(Math.log(x)) - Math.abs(Math.log(y)));
}
export const zoomEffect = (a, b) => zoomRatios(a, b).at(-1) ?? 1;
export const zoomReturn = (a, b) => { const rs = zoomRatios(a, b); return rs.length ? rs[Math.floor((rs.length - 1) / 2)] : 1; };
