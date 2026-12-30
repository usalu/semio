export function installFrameTransformWitness() {
  const proto = CanvasRenderingContext2D.prototype;
  const records = new WeakMap();
  const states = new WeakMap();
  window.__semioFrameTransformV1 = records;
  for (const name of ["width", "height"]) {
    const descriptor = Object.getOwnPropertyDescriptor(HTMLCanvasElement.prototype, name);
    if (!descriptor?.configurable || !descriptor.set) throw Error("Canvas dimensions cannot be witnessed");
    Object.defineProperty(HTMLCanvasElement.prototype, name, { ...descriptor, set(value) { descriptor.set.call(this, value); records.delete(this); states.delete(this); } });
  }
  const wrap = (name, inspect) => {
    const original = proto[name];
    proto[name] = function (...args) {
      const answer = original.apply(this, args);
      const canvas = this.canvas;
      const surface = canvas?.closest?.('[data-drawing-surface][data-surface-id]');
      if (surface && surface.querySelector("canvas") === canvas && !canvas.matches?.('[data-slot="tool-run-trace-2d"]')) inspect(this, canvas, args);
      return answer;
    };
  };
  wrap("setTransform", (context, canvas, args) => {
    const state = states.get(canvas) ?? {};
    const [a,b,c,d,e,f] = args;
    const diagonal = args.length === 6 && [a,b,c,d,e,f].every(Number.isFinite) && a > 0 && a === d && b === 0 && c === 0 && e === 0 && f === 0;
    if (state.phase === "cleared" && diagonal) state.phase = "base";
    else state.phase = diagonal && a === 1 ? "identity" : "other";
    states.set(canvas, state);
  });
  wrap("clearRect", (context, canvas, [x,y,width,height]) => {
    const state = states.get(canvas) ?? {};
    if (state.phase === "identity" && x === 0 && y === 0 && width === canvas.width && height === canvas.height) { records.delete(canvas); state.phase = "cleared"; }
    else state.phase = "other";
    states.set(canvas, state);
  });
  wrap("translate", (context, canvas, [x,y]) => {
    const state = states.get(canvas) ?? {};
    state.phase = state.phase === "base" && Number.isFinite(x) && Number.isFinite(y) ? "translated" : "other";
    states.set(canvas, state);
  });
  wrap("scale", (context, canvas, [x,y]) => {
    const state = states.get(canvas) ?? {};
    if (state.phase === "translated" && Number.isFinite(x) && x > 0 && x === y) {
      const { a,b,c,d,e,f } = context.getTransform();
      if ([a,b,c,d,e,f].every(Number.isFinite) && a > 0 && a === d && b === 0 && c === 0) records.set(canvas, { matrix: [a,b,c,d,e,f], width: canvas.width, height: canvas.height });
    }
    state.phase = "other";
    states.set(canvas, state);
  });
}

export function sampleWitnessedRectangleEdges(selector, width, height) {
  const canvas = Array.from(document.querySelectorAll(selector)).find((candidate) => candidate.clientWidth > 0 && candidate.clientHeight > 0);
  const context = canvas?.getContext("2d");
  const record = canvas && window.__semioFrameTransformV1?.get(canvas);
  if (!canvas || !context || !record || record.width !== canvas.width || record.height !== canvas.height || !(width > 0 && height > 0)) return null;
  const [a,b,c,d,e,f] = record.matrix;
  const radius = Math.max(1, Math.ceil(canvas.width / canvas.clientWidth / 2));
  const darkest = (x,y) => {
    const left = Math.floor(a*x+c*y+e)-radius, top = Math.floor(b*x+d*y+f)-radius, side = 2*radius+1;
    if (left < 0 || top < 0 || left+side > canvas.width || top+side > canvas.height) return null;
    const pixels = context.getImageData(left,top,side,side).data;
    let minimum = 255;
    for (let i=0;i<pixels.length;i+=4) minimum = Math.min(minimum,(pixels[i]+pixels[i+1]+pixels[i+2])/3);
    return minimum;
  };
  const margin = Math.max(1.5, 4 * (canvas.width / canvas.clientWidth) / a);
  const pairs = [[[width/2,-margin],[width/2,0]],[[width/2,height+margin],[width/2,height]],[[-margin,height/2],[0,height/2]],[[width,-margin],[width,height/2]]];
  const samples = pairs.map(([outside,inside]) => [darkest(...outside),darkest(...inside)]);
  return samples.some((pair) => pair.includes(null)) ? null : samples.map(([outside,inside]) => outside-inside);
}

export function decideWitnessedRectangle(expected, stale) {
  if (!Array.isArray(expected) || !Array.isArray(stale) || expected.length !== 4 || stale.length !== 4 || ![...expected, ...stale].every(Number.isFinite)) return false;
  return expected.every((contrast) => contrast >= 32) && stale[3] < expected[3] * 0.5;
}

export function planWitnessedFrame(pair, zoomAttempts) {
  const frame = pair?.frame, canvas = pair?.canvas;
  const matrix = frame?.matrix;
  if (!frame || !canvas || frame.width !== canvas.width || frame.height !== canvas.height || !Array.isArray(matrix) || matrix.length !== 6 || !matrix.every(Number.isFinite) || !(matrix[0] > 0) || matrix[0] !== matrix[3] || matrix[1] !== 0 || matrix[2] !== 0) return "wait";
  if (decideWitnessedRectangle(pair.expected, pair.stale)) return "accept";
  if (pair.expected === null || pair.stale === null) return zoomAttempts >= 8 ? "refuse" : "zoom";
  return "wait";
}

export function createWitnessCapture() {
  let accepted = null;
  return {
    offer(pair, attempts) {
      if (accepted !== null) throw Error("A frame was already accepted");
      const next = planWitnessedFrame(pair, attempts);
      if (next === "accept") accepted = structuredClone(pair);
      return next;
    },
    take() {
      if (accepted === null) throw Error("No frame was accepted");
      return accepted;
    },
  };
}
