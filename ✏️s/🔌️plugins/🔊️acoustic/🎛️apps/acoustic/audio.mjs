import { synthesizeSpeechProbe } from "./speech.mjs";
import { OCTAVE_BANDS } from "./engine.mjs";

const referenceDistance = 1;
const referenceAmplitude = Math.sqrt(1 / (4 * Math.PI * referenceDistance ** 2));
const maxTailSeconds = 8;
const bandQ = Math.SQRT2;
const updateInterval = 55;

const clamp = (value, min, max) => Math.min(max, Math.max(min, value));
const level = (value) => (Number.isFinite(value) ? clamp(value, 0, 1) : 0.35);
const amplitude = (energy, scale) => Math.sqrt(Math.max(0, energy || 0)) * scale;

export function listenerRelative({ x, y, z }, heading = 0) {
  const clean = (value) => (value === 0 ? 0 : value);
  const cos = Math.cos(heading);
  const sin = Math.sin(heading);
  return [clean(x * cos - y * sin), clean(z), clean(-(x * sin + y * cos))];
}

function randomSequence(seed) {
  return () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 2147483648 - 1;
  };
}

function signalBuffer(context, signal) {
  const duration = signal === "noise" ? 1.8 : signal === "speech" ? 2.8 : 3.2;
  const buffer = context.createBuffer(1, Math.ceil(context.sampleRate * duration), context.sampleRate);
  const channel = buffer.getChannelData(0);
  if (signal === "speech") {
    channel.set(synthesizeSpeechProbe(context.sampleRate));
    return buffer;
  }
  const random = randomSequence(97123);
  for (let index = 0; index < channel.length; index += 1) {
    const time = index / context.sampleRate;
    const white = random();
    if (signal === "noise") {
      channel[index] = white * 0.22 * clamp(time / 0.05, 0, 1) * clamp((duration - time) / 0.08, 0, 1);
    } else {
      const local = time % 1.6;
      channel[index] = local < 0.018 ? white * 0.68 * Math.exp(-local * 320) * Math.min(1, local * 2400) : 0;
    }
  }
  return buffer;
}

function filterAt(context, frequency) {
  const filter = context.createBiquadFilter();
  filter.type = "bandpass";
  filter.frequency.value = frequency;
  filter.Q.value = bandQ;
  return filter;
}

/** 🎚️ Approximate octave magnitudes with shelves halfway between adjacent bands. */
export function pathSpectrum(path, bands) {
  const values = path.bands;
  if (!values?.length || values.length !== bands.length) return { gain: amplitude(path.energy, 1), shelves: [] };
  const peak = Math.max(...values);
  if (!(peak > 0)) return { gain: 0, shelves: [] };
  const minimumRatio = 1e-8;
  const levels = values.map((value) => 10 * Math.log10(Math.max(value / peak, minimumRatio)));
  const shelves = [];
  for (let index = 1; index < bands.length; index += 1) {
    const decibels = levels[index] - levels[index - 1];
    if (Math.abs(decibels) < 1e-6) continue;
    shelves.push({ frequency: Math.sqrt(bands[index - 1].frequency * bands[index].frequency), decibels });
  }
  return { gain: Math.sqrt(Math.max(values[0], peak * minimumRatio)), shelves };
}

function renderPath(context, impulse, path, bands, heading, scale) {
  if (!(path.energy > 0)) return;
  const panner = context.createPanner();
  panner.panningModel = "HRTF";
  panner.rolloffFactor = 0;
  const [x, y, z] = listenerRelative(path.direction ?? { x: 0, y: 1, z: 0 }, heading);
  panner.positionX.value = x;
  panner.positionY.value = y;
  panner.positionZ.value = z;
  panner.connect(context.destination);

  const delay = context.createDelay(2);
  delay.delayTime.value = path.delay;
  impulse.connect(delay);
  const spectrum = pathSpectrum(path, bands);
  const gain = context.createGain();
  gain.gain.value = spectrum.gain * scale;
  let previous = delay.connect(gain);
  for (const { frequency, decibels } of spectrum.shelves) {
    const shelf = context.createBiquadFilter();
    shelf.type = "highshelf";
    shelf.frequency.value = frequency;
    shelf.gain.value = decibels;
    previous = previous.connect(shelf);
  }
  previous.connect(panner);
  return panner;
}

function renderTail(context, late, bands, scale, sourceIndex, outputs) {
  if (!late.some((band) => band.energy > 0 && band.rt60 > 0)) return;
  const noise = context.createBuffer(2, 2 * context.sampleRate, context.sampleRate);
  for (let channel = 0; channel < 2; channel += 1) {
    const random = randomSequence(40961 + channel * 7907 + sourceIndex * 131071);
    const samples = noise.getChannelData(channel);
    for (let sample = 0; sample < samples.length; sample += 1) samples[sample] = random();
  }
  for (const [index, band] of late.entries()) {
    if (!(band.energy > 0 && band.rt60 > 0)) continue;
    const duration = Math.min(maxTailSeconds, band.rt60 * 1.15);
    const fade = Math.min(0.008, duration / 4);
    const decay = Math.log(1000) / band.rt60;
    const frequency = bands[index].frequency;
    const rippleEnergy = (Math.PI * frequency) / (context.sampleRate * bandQ);
    const totalEnergy = (-Math.expm1(-2 * decay * duration) * context.sampleRate) / (2 * decay);
    const peak = amplitude(band.energy, scale) / Math.sqrt((totalEnergy * rippleEnergy * 2) / 3);
    const source = context.createBufferSource();
    source.buffer = noise;
    source.loop = true;
    const envelope = context.createGain();
    const start = band.start;
    const fall = start + duration - fade;
    envelope.gain.setValueAtTime(0, start);
    envelope.gain.linearRampToValueAtTime(peak * Math.exp(-decay * fade), start + fade);
    envelope.gain.exponentialRampToValueAtTime(peak * Math.exp(-decay * (duration - fade)), fall);
    envelope.gain.linearRampToValueAtTime(0, start + duration);
    source.connect(filterAt(context, frequency)).connect(envelope).connect(context.destination);
    outputs.push(envelope);
    source.start(start, 0.17 * index);
    source.stop(start + duration);
  }
}

function pairsForListener(target) {
  const pairs = Array.isArray(target) ? target : [target];
  if (!pairs.length || pairs.some((pair) => !pair?.direct)) throw new Error("Select at least one source and a receiver.");
  const { receiverId } = pairs[0];
  if (pairs.some((pair) => pair.receiverId !== receiverId)) throw new Error("Sources must share one listening position.");
  return pairs;
}

const impulseCache = [];
const maxCachedImpulses = 8;
const maxCachedBytes = 32 * 1024 * 1024;
let cachedBytes = 0;
let offlineRender = Promise.resolve();

function impulseKey(pairs, bands, { heading = 0, mode = "room", sampleRate = 48000 }) {
  const path = (value) => {
    const direction = value.direction ?? { x: 0, y: 1, z: 0 };
    return [value.delay, value.energy, [direction.x, direction.y, direction.z], value.bands];
  };
  const inputs = pairs.map((pair) => [path(pair.direct), mode === "room" ? pair.reflections.map(path) : [],
    mode === "room" ? (pair.late ?? []).map(({ start, rt60, energy }) => [start, rt60, energy]) : []]);
  return JSON.stringify([inputs, bands.map(({ frequency }) => frequency), heading, mode, sampleRate], (_key, value) => {
    if (value === undefined) return { special: "undefined" };
    if (typeof value === "number" && !Number.isFinite(value)) return { special: String(value) };
    if (Object.is(value, -0)) return { special: "-0" };
    return value;
  });
}

function completedImpulse(Offline, key) {
  const index = impulseCache.findIndex((entry) => entry.Offline === Offline && entry.key === key);
  if (index < 0) return undefined;
  const [entry] = impulseCache.splice(index, 1);
  impulseCache.push(entry);
  return entry.buffer;
}

function queueImpulse(target, bands, options) {
  const Offline = globalThis.OfflineAudioContext ?? globalThis.webkitOfflineAudioContext;
  if (!Offline) throw new Error("Offline audio rendering is unavailable.");
  const pairs = pairsForListener(target);
  const key = impulseKey(pairs, bands, options);
  const cached = completedImpulse(Offline, key);
  if (cached) return Promise.resolve(cached);
  const request = offlineRender.then(async () => {
    options.signal?.throwIfAborted();
    const cached = completedImpulse(Offline, key);
    if (cached) return cached;
    const buffer = await renderImpulse(pairs, bands, options, Offline);
    options.signal?.throwIfAborted();
    const bytes = buffer.length * (buffer.numberOfChannels ?? 2) * 4;
    if (Number.isFinite(bytes) && bytes >= 0 && bytes <= maxCachedBytes) {
      while (impulseCache.length >= maxCachedImpulses || cachedBytes + bytes > maxCachedBytes) {
        cachedBytes -= impulseCache.shift().bytes;
      }
      impulseCache.push({ Offline, key, buffer, bytes });
      cachedBytes += bytes;
    }
    return buffer;
  });
  offlineRender = request.then(() => undefined, () => undefined);
  return request;
}

async function renderImpulse(pairs, bands, { heading = 0, mode = "room", sampleRate = 48000, signal }, Offline) {
  const paths = pairs.flatMap((pair) => (mode === "room" ? [pair.direct, ...pair.reflections] : [pair.direct]));
  const tails = mode === "room" ? pairs.map((pair) => pair.late ?? []) : [];
  const duration = Math.max(0.08, ...paths.map((path) => path.delay + 0.06), ...tails.flatMap((tail) => tail.map((band) => band.start + Math.min(maxTailSeconds, (band.rt60 || 0) * 1.15) + 0.06)));
  const context = new Offline(2, Math.ceil(duration * sampleRate), sampleRate);
  const scale = 1 / referenceAmplitude;
  const source = context.createBufferSource();
  const impulse = context.createBuffer(1, 1, sampleRate);
  impulse.getChannelData(0)[0] = 1;
  source.buffer = impulse;
  const outputs = [];
  for (const path of paths) {
    const panner = renderPath(context, source, path, bands, heading, scale);
    if (panner) outputs.push(panner);
  }
  for (const [index, tail] of tails.entries()) renderTail(context, tail, bands, scale, index, outputs);
  source.start();
  const rendering = context.startRendering();
  if (!signal) return rendering;

  let abort;
  const closed = new Promise((_, reject) => {
    abort = () => {
      for (const output of outputs) output.disconnect();
      if (typeof context.close === "function") {
        Promise.resolve().then(() => context.close()).then(() => reject(signal.reason), () => undefined);
      }
    };
    signal.addEventListener("abort", abort, { once: true });
    if (signal.aborted) abort();
  });
  try {
    return await Promise.race([rendering, closed]);
  } finally {
    signal.removeEventListener("abort", abort);
  }
}

export function encodeWave(buffer) {
  const byteCount = buffer.length * 4;
  const wave = new ArrayBuffer(44 + byteCount);
  const view = new DataView(wave);
  const marker = (offset, value) => {
    for (const [index, character] of Array.from(value).entries()) view.setUint8(offset + index, character.charCodeAt(0));
  };
  marker(0, "RIFF");
  view.setUint32(4, 36 + byteCount, true);
  marker(8, "WAVE");
  marker(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true);
  view.setUint16(22, 2, true);
  view.setUint32(24, buffer.sampleRate, true);
  view.setUint32(28, buffer.sampleRate * 4, true);
  view.setUint16(32, 4, true);
  view.setUint16(34, 16, true);
  marker(36, "data");
  view.setUint32(40, byteCount, true);
  const left = buffer.getChannelData(0);
  const right = buffer.getChannelData(1);
  let peak = 1;
  for (let index = 0; index < buffer.length; index += 1) peak = Math.max(peak, Math.abs(left[index]), Math.abs(right[index]));
  const pcm = (value) => {
    const sample = clamp(value / peak, -1, 1);
    return Math.round(sample * (sample < 0 ? 32768 : 32767));
  };
  for (let index = 0; index < buffer.length; index += 1) {
    view.setInt16(44 + index * 4, pcm(left[index]), true);
    view.setInt16(46 + index * 4, pcm(right[index]), true);
  }
  return new Blob([wave], { type: "audio/wav" });
}

/** 🎧️ Renders the unquantized room impulse used for playback analysis and WAV export. */
export async function renderImpulseResponse(pair, bands, { heading = 0, mode = "room", sampleRate = 48000, signal } = {}) {
  signal?.throwIfAborted();
  const request = queueImpulse(pair, bands, { heading, mode, sampleRate, signal });
  if (!signal) return request;
  let abort;
  const cancelled = new Promise((_, reject) => {
    abort = () => reject(signal.reason);
    signal.addEventListener("abort", abort, { once: true });
  });
  try {
    const response = await Promise.race([request, cancelled]);
    signal.throwIfAborted();
    return response;
  } finally {
    signal.removeEventListener("abort", abort);
  }
}

export async function exportImpulseResponse(pair, bands, options = {}) {
  options.signal?.throwIfAborted();
  if (options.mode === "dry") {
    const sampleRate = options.sampleRate ?? 48000;
    if (!Number.isInteger(sampleRate) || sampleRate < 8000 || sampleRate > 192000) throw new RangeError("Invalid sample rate.");
    const impulse = new Float32Array(Math.ceil(sampleRate * 0.02));
    impulse[0] = 1;
    return encodeWave({ length: impulse.length, sampleRate, getChannelData: () => impulse });
  }
  return encodeWave(await renderImpulseResponse(pair, bands, options));
}

export function createAudioPlayer({ onEnded, onError } = {}) {
  let context;
  let master;
  let mixGate;
  let monitorDry, monitorWet, monitorFilter;
  let monitorBand = null;
  let gateHeld = false;
  let input;
  let roomInput;
  let splitter;
  let source;
  let output;
  let pending;
  let timer;
  let endTimer;
  let rendering = false;
  let responseController;
  let playing = false;
  let disposed = false;
  let revision = 0;
  let requestId = 0;
  let scheduled;
  let playhead;
  const disconnectTimers = new Map();

  function open() {
    if (disposed) throw new Error("This audio player has been closed.");
    if (context) return context;
    const Audio = globalThis.AudioContext ?? globalThis.webkitAudioContext;
    if (!Audio) throw new Error("Web Audio is unavailable.");
    context = new Audio();
    master = context.createGain();
    master.gain.value = 0;
    const limiter = context.createDynamicsCompressor();
    limiter.threshold.value = -9;
    limiter.knee.value = 8;
    limiter.ratio.value = 16;
    limiter.attack.value = 0.003;
    limiter.release.value = 0.16;
    mixGate = context.createGain();
    monitorDry = context.createGain();
    monitorWet = context.createGain();
    monitorFilter = context.createBiquadFilter();
    monitorFilter.type = "bandpass";
    monitorFilter.Q.value = bandQ;
    monitorFilter.frequency.value = monitorBand ?? 1000;
    monitorDry.gain.value = monitorBand === null ? 1 : 0;
    monitorWet.gain.value = monitorBand === null ? 0 : 1;
    mixGate.connect(monitorDry).connect(master);
    mixGate.connect(monitorFilter).connect(monitorWet).connect(master);
    master.connect(limiter).connect(context.destination);
    return context;
  }

  function setMonitor(value) {
    if (value !== null && !OCTAVE_BANDS.includes(value)) throw new RangeError("Invalid monitor band.");
    monitorBand = value;
    if (!context) return;
    const now = context.currentTime;
    if (value !== null) {
      monitorFilter.frequency.cancelScheduledValues(now);
      monitorFilter.frequency.setTargetAtTime(value, now, 0.015);
    }
    for (const [gain, target] of [[monitorDry.gain, value === null ? 1 : 0], [monitorWet.gain, value === null ? 0 : 1]]) {
      gain.cancelScheduledValues(now);
      gain.setTargetAtTime(target, now, 0.015);
    }
  }

  function setVolume(value) {
    if (master) master.gain.setTargetAtTime(level(value), context.currentTime, 0.012);
  }

  function position() {
    if (!playhead) return undefined;
    const elapsed = Math.max(0, context.currentTime - playhead.startedAt);
    const position = playhead.offset + elapsed;
    return playhead.loop ? position % playhead.duration : Math.min(position, playhead.duration);
  }

  function stop() {
    revision += 1;
    requestId += 1;
    responseController?.abort();
    playing = false;
    gateHeld = false;
    if (mixGate) mixGate.gain.setValueAtTime(1, context.currentTime);
    pending = undefined;
    scheduled = undefined;
    clearTimeout(timer);
    clearTimeout(endTimer);
    if (source) {
      source.onended = null;
      if (playhead) source.stop();
      source.disconnect();
    }
    for (const [id, branch] of disconnectTimers) {
      clearTimeout(id);
      branch.node?.disconnect();
      branch.gain.disconnect();
    }
    disconnectTimers.clear();
    input?.disconnect();
    if (splitter) {
      splitter.disconnect();
      roomInput.disconnect();
    }
    output?.node?.disconnect();
    output?.gain.disconnect();
    input = roomInput = splitter = source = output = playhead = undefined;
  }

  function connectInput() {
    input = context.createGain();
    source.connect(input);
    roomInput = input;
    const channels = source.buffer.numberOfChannels;
    if (channels > 1) {
      roomInput = context.createGain();
      roomInput.gain.value = 1 / channels;
      splitter = context.createChannelSplitter(channels);
      input.connect(splitter);
      for (let channel = 0; channel < channels; channel += 1) splitter.connect(roomInput, channel);
    }
  }

  function connectResponse(buffer) {
    const fade = context.createGain();
    const now = context.currentTime;
    fade.gain.setValueAtTime(0, now);
    fade.gain.linearRampToValueAtTime(1, now + 0.045);
    fade.connect(mixGate);
    const feed = buffer ? roomInput : input;
    let node;
    if (buffer) {
      node = context.createConvolver();
      node.normalize = false;
      node.buffer = buffer;
      feed.connect(node).connect(fade);
    } else {
      feed.connect(fade);
    }
    if (output) {
      const previous = output;
      previous.gain.gain.cancelScheduledValues(now);
      previous.gain.gain.setTargetAtTime(0, now, 0.016);
      const id = setTimeout(() => {
        previous.feed.disconnect(previous.node ?? previous.gain);
        previous.node?.disconnect();
        previous.gain.disconnect();
        disconnectTimers.delete(id);
      }, 110);
      disconnectTimers.set(id, previous);
    }
    output = { feed, node, gain: fade };
  }

  async function response(pair, bands, { heading, mode }) {
    if (mode === "dry" || (Array.isArray(pair) && !pair.length)) return null;
    const controller = new AbortController();
    responseController = controller;
    try {
      return await renderImpulseResponse(pair, bands, { heading, mode, sampleRate: context.sampleRate, signal: controller.signal });
    } finally {
      if (responseController === controller) responseController = undefined;
    }
  }

  async function flush() {
    if (rendering || !pending) return;
    rendering = true;
    const request = pending;
    pending = undefined;
    try {
      const buffer = await response(request.pair, request.bands, request);
      if (source && request.id === requestId) {
        if (gateHeld) {
          for (const [id, branch] of disconnectTimers) {
            clearTimeout(id);
            branch.feed.disconnect(branch.node ?? branch.gain);
            branch.node?.disconnect();
            branch.gain.disconnect();
          }
          disconnectTimers.clear();
          if (output) {
            output.feed.disconnect(output.node ?? output.gain);
            output.node?.disconnect();
            output.gain.disconnect();
            output = undefined;
          }
        }
        connectResponse(buffer);
        if (gateHeld && (request.mode === "dry" || !Array.isArray(request.pair) || request.pair.length)) {
          gateHeld = false;
          mixGate.gain.setValueAtTime(1, context.currentTime);
        }
      }
    } catch (error) {
      if (source && request.id === requestId) {
        scheduled = undefined;
        onError?.(error);
      }
    } finally {
      rendering = false;
      if (source && pending) timer = setTimeout(flush, updateInterval);
    }
  }

  function update(pair, bands, { heading = 0, mode = "room", volume, isolate = false } = {}) {
    if (!playing) return;
    if (volume !== undefined) setVolume(volume);
    if (scheduled?.pair === pair && scheduled?.bands === bands && scheduled?.heading === heading && scheduled?.mode === mode) return;
    if (isolate || (mode !== "dry" && Array.isArray(pair) && !pair.length)) {
      gateHeld = true;
      mixGate.gain.setValueAtTime(0, context.currentTime);
    }
    scheduled = pending = { id: ++requestId, pair, bands, heading, mode };
    responseController?.abort();
    clearTimeout(timer);
    if (source && !rendering) timer = setTimeout(flush, updateInterval);
  }

  async function play(pair, bands, { signal = "pulse", buffer, heading = 0, mode = "room", volume = 0.35, loop = true, offset = 0 } = {}) {
    stop();
    const current = revision;
    try {
      const audio = open();
      playing = true;
      setVolume(volume);
      scheduled = { pair, bands, heading, mode };
      await audio.resume();
      let initial, request;
      for (;;) {
        if (current !== revision) return false;
        request = scheduled;
        try {
          initial = await response(request.pair, request.bands, request);
        } catch (error) {
          if (request === scheduled) throw error;
          continue;
        }
        if (request === scheduled) break;
      }
      pending = undefined;
      gateHeld = request.mode !== "dry" && Array.isArray(request.pair) && !request.pair.length;
      mixGate.gain.setValueAtTime(gateHeld ? 0 : 1, audio.currentTime);
      source = audio.createBufferSource();
      source.buffer = buffer ?? signalBuffer(audio, signal);
      source.loop = loop;
      connectInput();
      connectResponse(initial);
      source.onended = () => {
        if (current !== revision) return;
        const tail = Math.max(0, output?.node?.buffer?.duration ?? 0);
        endTimer = setTimeout(
          () => {
            if (current !== revision) return;
            stop();
            onEnded?.();
          },
          tail * 1000 + 100,
        );
      };
      const duration = source.buffer.duration;
      const start = Math.min(duration, Number.isFinite(offset) ? Math.max(0, offset) : 0);
      const startOffset = loop && start === duration ? 0 : start;
      const startedAt = audio.currentTime;
      source.start(startedAt, startOffset);
      playhead = { offset: startOffset, startedAt, duration, loop };
      if (pending) timer = setTimeout(flush, updateInterval);
      return true;
    } catch (error) {
      if (current !== revision) return false;
      stop();
      throw error;
    }
  }

  return {
    play,
    update,
    setVolume,
    setMonitor,
    position,
    stop,
    get playing() {
      return playing;
    },
    async decode(file) {
      if (file.size > 25 * 1024 * 1024) throw new Error("The audio file exceeds 25 MiB.");
      const decoded = await open().decodeAudioData(await file.arrayBuffer());
      if (decoded.duration > 180) throw new Error("The audio file exceeds 180 seconds.");
      return decoded;
    },
    dispose() {
      stop();
      disposed = true;
      if (context) void context.close().catch(() => undefined);
    },
  };
}
