import assert from "node:assert/strict";
import test from "node:test";
import { createAudioPlayer, encodeWave, exportImpulseResponse, listenerRelative, pathSpectrum, renderImpulseResponse } from "./audio.mjs";

test("listener-relative direction uses +y as forward and z as up", () => {
  assert.deepEqual(listenerRelative({ x: 0, y: 1, z: 0 }, 0), [0, 0, -1]);
  assert.deepEqual(listenerRelative({ x: 1, y: 0, z: 0 }, 0), [1, 0, 0]);
  const rotated = listenerRelative({ x: 1, y: 0, z: 0 }, Math.PI / 2);
  assert.ok(Math.abs(rotated[0]) < 1e-12);
  assert.equal(rotated[2], -1);
});

test("stereo PCM WAV has valid headers, channel order and peak normalization", async () => {
  const blob = encodeWave({
    length: 3,
    sampleRate: 48000,
    getChannelData: (channel) => (channel ? Float32Array.of(0, -0.5, 1.5) : Float32Array.of(0.5, 0, -1.5)),
  });
  const bytes = await blob.arrayBuffer();
  const view = new DataView(bytes);
  const marker = (offset) => String.fromCharCode(...new Uint8Array(bytes, offset, 4));
  assert.equal(blob.type, "audio/wav");
  assert.equal(marker(0), "RIFF");
  assert.equal(view.getUint32(4, true), bytes.byteLength - 8);
  assert.equal(marker(8), "WAVE");
  assert.equal(marker(12), "fmt ");
  assert.equal(view.getUint16(20, true), 1);
  assert.equal(view.getUint16(22, true), 2);
  assert.equal(view.getUint32(24, true), 48000);
  assert.equal(view.getUint32(28, true), 192000);
  assert.equal(marker(36), "data");
  assert.equal(view.getUint32(40, true), 12);
  assert.deepEqual(
    Array.from({ length: 6 }, (_, index) => view.getInt16(44 + index * 2, true)),
    [10922, 0, 0, -10923, -32768, 32767],
  );
});

test("path spectral gains preserve flat amplitude and represent energy differences in dB", () => {
  const bands = [{ frequency: 125 }, { frequency: 250 }, { frequency: 500 }];
  assert.deepEqual(pathSpectrum({ energy: 0.25, bands: [0.25, 0.25, 0.25] }, bands), { gain: 0.5, shelves: [] });
  const result = pathSpectrum({ energy: 0.5, bands: [0.25, 0.01, 1] }, bands);
  assert.equal(result.gain, 0.5);
  assert.deepEqual(
    result.shelves.map(({ frequency }) => frequency),
    [Math.sqrt(125 * 250), Math.sqrt(250 * 500)],
  );
  assert.ok(Math.abs(result.shelves[0].decibels - 10 * Math.log10(0.01 / 0.25)) < 1e-10);
  assert.equal(result.shelves[1].decibels, 20);
  assert.equal(pathSpectrum({ energy: 1 / 3, bands: [1, 0, 0] }, bands).shelves[0].decibels, -80);
  assert.deepEqual(pathSpectrum({ energy: 0.25 }, bands), { gain: 0.5, shelves: [] });
});

test("procedural speech probe has deterministic voiced vowels and consonant transients", async () => {
  const { synthesizeSpeechProbe } = await import("./speech.mjs");
  const rate = 48000;
  const samples = synthesizeSpeechProbe(rate);
  assert.equal(samples.length, Math.ceil(2.8 * rate));
  assert.deepEqual(samples, synthesizeSpeechProbe(rate));
  assert.ok(samples.every(Number.isFinite));
  assert.ok(samples.every((value) => Math.abs(value) <= 1));
  assert.ok(samples.slice(-rate / 5).every((value) => value === 0));
  const rms = (start, end) => Math.sqrt(samples.slice(start * rate, end * rate).reduce((sum, value) => sum + value * value, 0) / ((end - start) * rate));
  assert.ok(rms(0.18, 0.28) > 0.015);
  assert.ok(rms(0.045, 0.085) > 0.005);
  const correlation = (start, length, lag) => {
    let product = 0,
      aa = 0,
      bb = 0;
    for (let i = start; i < start + length; i++) {
      product += samples[i] * samples[i + lag];
      aa += samples[i] ** 2;
      bb += samples[i + lag] ** 2;
    }
    return product / Math.sqrt(aa * bb);
  };
  assert.ok(correlation(Math.floor(0.18 * rate), 3000, 384) > 0.35);
  assert.ok(Math.abs(correlation(Math.floor(0.045 * rate), 1000, 384)) < 0.2);
  assert.equal(synthesizeSpeechProbe(16000).length, 44800);
  assert.throws(() => synthesizeSpeechProbe(0));
});

test("independent FFT identifies voiced formant emphasis", async () => {
  const { createRequire } = await import("node:module");
  const math = createRequire(import.meta.url)("mathjs");
  const { synthesizeSpeechProbe } = await import("./speech.mjs");
  const samples = synthesizeSpeechProbe(48000);
  const length = 4096;
  const offset = Math.floor(0.18 * 48000);
  const window = Array.from({ length }, (_, i) => samples[offset + i] * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / (length - 1))));
  const spectrum = math.fft(window);
  const magnitude = (frequency) => math.abs(spectrum[Math.round((frequency * length) / 48000)]);
  assert.ok(magnitude(750) > 1.5 * magnitude(500));
  assert.ok(magnitude(1250) > 1.5 * magnitude(1000));
});

test("offline mixes serialize and skip a cancelled export that is still queued", async () => {
  const prior = globalThis.OfflineAudioContext;
  const releases = [];
  let contexts = 0;
  globalThis.OfflineAudioContext = class {
    constructor(channels, length, sampleRate) {
      contexts += 1;
      this.rendered = this.createBuffer(channels, length, sampleRate);
    }
    createBufferSource() { return { start() {} }; }
    createBuffer(count, length, sampleRate) {
      const channels = Array.from({ length: count }, () => new Float32Array(length));
      return { length, sampleRate, getChannelData: (index) => channels[index] };
    }
    startRendering() {
      return new Promise((resolve) => releases.push(() => resolve(this.rendered)));
    }
  };
  const pair = { direct: { energy: 0, delay: 0 }, reflections: [], late: [] };
  const cancel = new AbortController();
  const first = exportImpulseResponse(pair, []);
  const cancelled = exportImpulseResponse(pair, [], { signal: cancel.signal });
  const third = exportImpulseResponse(pair, []);
  const checkCancelled = assert.rejects(cancelled, { name: "AbortError" });
  cancel.abort();
  try {
    await Promise.resolve();
    assert.equal(contexts, 1);
    const rejectedWhileQueued = await Promise.race([checkCancelled.then(() => true), new Promise((resolve) => setImmediate(() => resolve(false)))]);
    releases.shift()();
    await Promise.all([first, checkCancelled]);
    assert.equal(rejectedWhileQueued, true, "cancellation must settle while the previous render is held");
    await Promise.resolve();
    assert.equal(contexts, 1);
    assert.equal((await third).type, "audio/wav");
  } finally {
    for (const release of releases) release();
    globalThis.OfflineAudioContext = prior;
  }
});

test("completed offline renders use bounded shared LRU and honor backend, rate and cancellation", async () => {
  const prior = globalThis.OfflineAudioContext;
  let contexts = 0;
  const makeBackend = () => class {
    constructor(count, length, sampleRate) {
      contexts += 1;
      this.rendered = this.createBuffer(count, length, sampleRate);
      this.rendered.getChannelData(0)[0] = contexts / 100;
    }
    createBufferSource() { return { start() {} }; }
    createBuffer(count, length, sampleRate) {
      const channels = Array.from({ length: count }, () => new Float32Array(length));
      return { length, sampleRate, numberOfChannels: count, getChannelData: (index) => channels[index] };
    }
    async startRendering() { return this.rendered; }
  };
  const pair = (delay) => ({ receiverId: "same", direct: { energy: 0, delay }, reflections: [], late: [] });
  const backend = makeBackend();
  globalThis.OfflineAudioContext = backend;
  try {
    const a = await renderImpulseResponse(pair(0.01), []);
    const b = await renderImpulseResponse(pair(0.02), []);
    assert.notEqual(a, b);
    assert.equal(await renderImpulseResponse(pair(0.01), []), a);
    assert.deepEqual(await (await exportImpulseResponse(pair(0.01), [])).arrayBuffer(), await (await exportImpulseResponse(pair(0.01), [])).arrayBuffer());
    assert.equal(contexts, 2);
    const abort = new AbortController(); abort.abort();
    await assert.rejects(renderImpulseResponse(pair(0.01), [], { signal: abort.signal }), { name: "AbortError" });
    assert.equal(contexts, 2);
    const rate = await renderImpulseResponse(pair(0.01), [], { sampleRate: 44100 });
    assert.equal(rate.sampleRate, 44100);
    assert.equal(contexts, 3);
    for (let i = 3; i <= 8; i++) await renderImpulseResponse(pair(i / 100), []);
    assert.equal(contexts, 9);
    await renderImpulseResponse(pair(0.02), []);
    assert.equal(contexts, 10, "least recently used response is evicted");
    globalThis.OfflineAudioContext = makeBackend();
    const other = await renderImpulseResponse(pair(0.01), []);
    assert.notEqual(other, a);
    assert.equal(contexts, 11);
  } finally { globalThis.OfflineAudioContext = prior; }
});

test("cache identity follows ordered path, tail, band and rendering inputs", async () => {
  const prior = globalThis.OfflineAudioContext;
  let contexts = 0;
  globalThis.OfflineAudioContext = class {
    constructor(count, length, sampleRate) { contexts++; this.rendered = this.createBuffer(count, length, sampleRate); }
    createBufferSource() { return { start() {} }; }
    createBuffer(count, length, sampleRate) {
      const channels = Array.from({ length: count }, () => new Float32Array(length));
      return { length, sampleRate, numberOfChannels: count, getChannelData: (index) => channels[index] };
    }
    async startRendering() { return this.rendered; }
  };
  const base = { receiverId: "same", direct: { energy: 0, delay: 0.01, direction: { x: 0, y: 1, z: 0 }, bands: [0] },
    reflections: [{ energy: 0, delay: 0.02 }, { energy: 0, delay: 0.03 }], late: [{ start: 0.1, rt60: 0, energy: 0 }] };
  const band = [{ frequency: 125 }];
  try {
    const first = await renderImpulseResponse(base, band);
    const reordered = structuredClone(base);
    reordered.direct.direction = { z: 0, x: 0, y: 1 };
    assert.equal(await renderImpulseResponse(reordered, band), first);
    const variants = [
      [base, band, { heading: 0.1 }],
      [base, band, { mode: "direct" }],
      [base, [{ frequency: 250 }], {}],
      [{ ...base, direct: { ...base.direct, delay: 0.011 } }, band, {}],
      [{ ...base, direct: { ...base.direct, direction: { x: 1, y: 0, z: 0 } } }, band, {}],
      [{ ...base, direct: { ...base.direct, bands: [-1] } }, band, {}],
      [{ ...base, reflections: [...base.reflections].reverse() }, band, {}],
      [{ ...base, late: [{ ...base.late[0], start: 0.11 }] }, band, {}],
    ];
    for (const [pair, bands, options] of variants) await renderImpulseResponse(pair, bands, options);
    assert.equal(contexts, variants.length + 1);
  } finally { globalThis.OfflineAudioContext = prior; }
});

test("live convolver and exports share the same completed response", async () => {
  const previousOffline = globalThis.OfflineAudioContext;
  const previousAudio = globalThis.AudioContext;
  let contexts = 0, convolver;
  const node = () => ({ connect: (target) => target, disconnect() {} });
  const param = () => ({ value: 0, setTargetAtTime() {}, setValueAtTime() {}, linearRampToValueAtTime() {}, cancelScheduledValues() {} });
  globalThis.OfflineAudioContext = class {
    constructor(count, length, sampleRate) { contexts++; this.rendered = this.createBuffer(count, length, sampleRate); }
    createBufferSource() { return { start() {} }; }
    createBuffer(count, length, sampleRate) {
      const channels = Array.from({ length: count }, () => new Float32Array(length));
      return { length, sampleRate, numberOfChannels: count, getChannelData: (index) => channels[index] };
    }
    async startRendering() { return this.rendered; }
  };
  globalThis.AudioContext = class {
    currentTime = 0; sampleRate = 48000; destination = node();
    createGain() { return { ...node(), gain: param() }; }
    createBiquadFilter() { return { ...node(), frequency: param(), Q: param() }; }
    createDynamicsCompressor() { return { ...node(), threshold: param(), knee: param(), ratio: param(), attack: param(), release: param() }; }
    createBufferSource() { return { ...node(), start() {}, stop() {} }; }
    createConvolver() { convolver = node(); return convolver; }
    async resume() {}
    async close() {}
  };
  const player = createAudioPlayer();
  const pair = { receiverId: "same", direct: { energy: 0, delay: 0 }, reflections: [], late: [] };
  try {
    const response = await renderImpulseResponse(pair, []);
    assert.equal(await player.play(pair, [], { buffer: { duration: 1, numberOfChannels: 1 } }), true);
    assert.equal(convolver.buffer, response);
    await exportImpulseResponse(pair, []);
    assert.equal(contexts, 1);
  } finally { player.dispose(); globalThis.OfflineAudioContext = previousOffline; globalThis.AudioContext = previousAudio; }
});

test("an abort during rendering rejects and does not populate the completed cache", async () => {
  const prior = globalThis.OfflineAudioContext;
  let contexts = 0, release;
  globalThis.OfflineAudioContext = class {
    constructor(count, length, sampleRate) { contexts++; this.rendered = this.createBuffer(count, length, sampleRate); }
    createBufferSource() { return { start() {} }; }
    createBuffer(count, length, sampleRate) {
      const channels = Array.from({ length: count }, () => new Float32Array(length));
      return { length, sampleRate, numberOfChannels: count, getChannelData: (index) => channels[index] };
    }
    startRendering() { return new Promise((resolve) => { release = () => resolve(this.rendered); }); }
  };
  const pair = { direct: { energy: 0, delay: 0 }, reflections: [], late: [] };
  const controller = new AbortController();
  try {
    const pending = renderImpulseResponse(pair, [], { signal: controller.signal });
    const rejected = assert.rejects(pending, { name: "AbortError" });
    await Promise.resolve();
    controller.abort();
    const releasedCaller = await Promise.race([rejected.then(() => true), new Promise((resolve) => setImmediate(() => resolve(false)))]);
    const next = renderImpulseResponse(pair, []);
    await Promise.resolve();
    assert.equal(contexts, 1, "the native renderer must stay serialized until the held render settles");
    release();
    await rejected;
    await new Promise((resolve) => setImmediate(resolve));
    assert.equal(contexts, 2);
    release();
    await next;
    assert.equal(releasedCaller, true, "cancellation must release the caller before native rendering finishes");
  } finally { globalThis.OfflineAudioContext = prior; }
});

for (const backend of ["close", "drain-silence", "close-refused"]) {
  test("aborting an active impulse detaches its graph with " + backend, async () => {
    const previous = globalThis.OfflineAudioContext;
    const contexts = [];
    globalThis.OfflineAudioContext = class {
      constructor(count, length, rate) {
        this.rendered = this.createBuffer(count, length, rate);
        this.branches = [];
        contexts.push(this);
        if (backend !== "drain-silence") this.close = async () => {
          assert.ok(this.branches.every(branch => branch.disconnected));
          if (backend === "close-refused") throw Error("Close unsupported");
        };
      }
      createPanner() {
        const node = this.createGain();
        node.positionX = {}; node.positionY = {}; node.positionZ = {};
        this.branches.push(node);
        return node;
      }
      createDelay() { return { connect: target => target, delayTime: {} }; }
      createGain() {
        const node = { gain: {}, connect: target => target, disconnect: () => { node.disconnected = true; this.maybeDrain(); } };
        return node;
      }
      createBufferSource() { return { connect() {}, start() {} }; }
      createBuffer(numberOfChannels, length, sampleRate) {
        const channels = Array.from({ length: numberOfChannels }, () => new Float32Array(length));
        return { numberOfChannels, length, sampleRate, getChannelData: index => channels[index] };
      }
      startRendering() { return new Promise(resolve => { this.release = () => resolve(this.rendered); }); }
      maybeDrain() {
        if (backend !== "close" && this.branches.every(branch => branch.disconnected)) this.release();
      }
    };
    const pair = { direct: { energy: 1, delay: 0.02 }, reflections: [], late: [] };
    const controller = new AbortController(), replacement = new AbortController();
    let next;
    try {
      const first = renderImpulseResponse(pair, [], { signal: controller.signal });
      const rejects = assert.rejects(first, { name: "AbortError" });
      await new Promise(resolve => setImmediate(resolve));
      assert.equal(contexts.length, 1);
      next = renderImpulseResponse(pair, [], { signal: replacement.signal });
      controller.abort();
      await rejects;
      await new Promise(resolve => setImmediate(resolve));
      assert.equal(contexts[0].branches[0].disconnected, true);
      assert.equal(contexts.length, 2, "replacement starts without a full abandoned render");
      contexts[1].release();
      assert.equal(await next, contexts[1].rendered, "a cancelled result is never cached");
    } finally {
      replacement.abort();
      contexts.forEach(context => context.release?.());
      await next?.catch(() => undefined);
      globalThis.OfflineAudioContext = previous;
    }
  });
}

test("start offsets and loop position use the audio clock", async () => {
  const prior = globalThis.AudioContext;
  let clock;
  const nodes = [];
  const param = () => ({ value: 0, setTargetAtTime() {}, setValueAtTime() {}, linearRampToValueAtTime() {} });
  const node = () => ({ connect: (target) => target, disconnect() {} });
  globalThis.AudioContext = class {
    constructor() { clock = this; }
    currentTime = 10;
    createGain() { return { ...node(), gain: param() }; }
    createBiquadFilter() { return { ...node(), frequency: param(), Q: param() }; }
    createDynamicsCompressor() {
      return { ...node(), threshold: param(), knee: param(), ratio: param(), attack: param(), release: param() };
    }
    destination = node();
    createBufferSource() {
      const source = { ...node(), start: (...args) => { source.started = args; }, stop: () => { source.stopped = true; } };
      nodes.push(source);
      return source;
    }
    async resume() {}
    async close() {}
  };
  const player = createAudioPlayer();
  try {
    assert.equal(player.position(), undefined);
    const buffer = { duration: 5, numberOfChannels: 1 };
    await player.play(null, null, { buffer, mode: "dry", offset: 2, loop: false });
    assert.deepEqual(nodes[0].started, [10, 2]);
    assert.equal(nodes[0].loop, false);
    clock.currentTime = 11.25;
    assert.equal(player.position(), 3.25);
    clock.currentTime = 16;
    assert.equal(player.position(), 5);
    await player.play(null, null, { buffer, mode: "dry", offset: 4, loop: true });
    assert.equal(nodes[0].stopped, true);
    assert.deepEqual(nodes[1].started, [16, 4]);
    clock.currentTime = 18.5;
    assert.equal(player.position(), 1.5);
    player.stop();
    assert.equal(player.position(), undefined);
    await player.play(null, null, { buffer, mode: "dry", offset: -3, loop: false });
    assert.equal(player.position(), 0);
  } finally {
    player.dispose();
    globalThis.AudioContext = prior;
  }
});


test("silent mix keeps the clip clock running and dry bypass restores output", async () => {
  const prior = globalThis.AudioContext;
  let clock;
  const gains = [];
  const param = () => ({ value: 0, setTargetAtTime(v) { this.value = v; }, setValueAtTime(v) { this.value = v; }, linearRampToValueAtTime(v) { this.value = v; }, cancelScheduledValues() {} });
  const node = () => ({ connect: (target) => target, disconnect() {} });
  globalThis.AudioContext = class {
    constructor() { clock = this; }
    currentTime = 10;
    destination = node();
    createGain() { const gain = { ...node(), gain: param() }; gains.push(gain); return gain; }
    createBiquadFilter() { return { ...node(), frequency: param(), Q: param() }; }
    createDynamicsCompressor() { return { ...node(), threshold: param(), knee: param(), ratio: param(), attack: param(), release: param() }; }
    createBufferSource() { return { ...node(), start() {}, stop() {} }; }
    async resume() {}
    async close() {}
  };
  const player = createAudioPlayer();
  try {
    await player.play([], [], { buffer: { duration: 10, numberOfChannels: 1 }, offset: 2 });
    assert.equal(gains[1].gain.value, 0);
    clock.currentTime = 13;
    assert.equal(player.position(), 5);
    player.update([], [], { mode: "dry" });
    await new Promise((resolve) => setTimeout(resolve, 90));
    assert.equal(gains[1].gain.value, 1);
    assert.equal(player.position(), 5);
    const samePair = [], sameBands = [];
    player.update(samePair, sameBands, { mode: "dry" });
    await new Promise((resolve) => setTimeout(resolve, 90));
    player.update(samePair, sameBands, { mode: "dry", isolate: true });
    assert.equal(gains[1].gain.value, 1, "identical settled isolated update stays audible");
    player.update([], [], { mode: "room", isolate: true });
    assert.equal(gains[1].gain.value, 0);
    assert.equal(player.position(), 5);
  } finally { player.dispose(); globalThis.AudioContext = prior; }
});


test("octave monitor validates bands and transitions without restarting transport", async () => {
  const prior = globalThis.AudioContext;
  let clock, filter;
  const gains = [];
  const param = () => ({ value: 0, cancelScheduledValues() {}, setTargetAtTime(v) { this.value = v; }, setValueAtTime(v) { this.value = v; }, linearRampToValueAtTime(v) { this.value = v; } });
  const node = () => ({ connect: (target) => target, disconnect() {} });
  globalThis.AudioContext = class {
    constructor() { clock = this; }
    currentTime = 10;
    destination = node();
    createGain() { const gain = { ...node(), gain: param() }; gains.push(gain); return gain; }
    createBiquadFilter() { filter = { ...node(), frequency: param(), Q: param() }; return filter; }
    createDynamicsCompressor() { return { ...node(), threshold: param(), knee: param(), ratio: param(), attack: param(), release: param() }; }
    createBufferSource() { return { ...node(), start() {}, stop() {} }; }
    async resume() {}
    async close() {}
  };
  const player = createAudioPlayer();
  try {
    assert.throws(() => player.setMonitor(123));
    player.setMonitor(1000);
    await player.play(null, null, { buffer: { duration: 10, numberOfChannels: 1 }, mode: "dry", offset: 2 });
    assert.equal(filter.type, "bandpass");
    assert.equal(filter.Q.value, Math.SQRT2);
    assert.equal(filter.frequency.value, 1000);
    assert.equal(gains[2].gain.value, 0);
    assert.equal(gains[3].gain.value, 1);
    clock.currentTime = 12;
    player.setMonitor(null);
    assert.equal(gains[2].gain.value, 1);
    assert.equal(gains[3].gain.value, 0);
    assert.equal(player.position(), 4);
    assert.equal(player.playing, true);
  } finally { player.dispose(); globalThis.AudioContext = prior; }
});

test("headphone playback skips obsolete queued audio and starts with the latest room", { timeout: 3000 }, async () => {
  const priorOffline = globalThis.OfflineAudioContext;
  const priorAudio = globalThis.AudioContext;
  const lengths = [];
  const convolvers = [];
  const waits = [];
  let release, onConvolver, holdNext = true;
  const node = () => ({ connect: (target) => target, disconnect() {} });
  const param = () => ({ value: 0, setTargetAtTime() {}, setValueAtTime() {}, linearRampToValueAtTime() {}, cancelScheduledValues() {} });
  globalThis.OfflineAudioContext = class {
    constructor(count, length, sampleRate) {
      lengths.push(length);
      this.output = this.createBuffer(count, length, sampleRate);
    }
    createBufferSource() { return { start() {} }; }
    createBuffer(count, length, sampleRate) {
      const channels = Array.from({ length: count }, () => new Float32Array(length));
      return { length, sampleRate, numberOfChannels: count, getChannelData: (index) => channels[index] };
    }
    startRendering() {
      if (!holdNext) return Promise.resolve(this.output);
      holdNext = false;
      return new Promise((resolve) => { release = () => resolve(this.output); });
    }
  };
  globalThis.AudioContext = class {
    currentTime = 0; sampleRate = 48000; destination = node();
    createGain() { return { ...node(), gain: param() }; }
    createBiquadFilter() { return { ...node(), frequency: param(), Q: param() }; }
    createDynamicsCompressor() { return { ...node(), threshold: param(), knee: param(), ratio: param(), attack: param(), release: param() }; }
    createBufferSource() { return { ...node(), start() {}, stop() {} }; }
    createConvolver() {
      const convolver = node();
      convolvers.push(convolver);
      queueMicrotask(() => onConvolver?.(convolver));
      return convolver;
    }
    async resume() {}
    async close() {}
  };
  const pair = (delay) => ({ receiverId: "latest", direct: { energy: 0, delay }, reflections: [], late: [] });
  const nextTurn = () => new Promise((resolve) => setImmediate(resolve));
  const options = { buffer: { duration: 10, numberOfChannels: 1 } };
  const player = createAudioPlayer();
  try {
    waits.push(renderImpulseResponse(pair(0.01), []));
    await nextTurn();
    const started = player.play(pair(0.14), [], options);
    waits.push(started);
    await nextTurn();
    player.update(pair(0.24), []);
    release();
    assert.equal(await started, true);
    assert.deepEqual(lengths, [3840, 14400], "only the held job and the latest response should render");
    assert.deepEqual(convolvers.map(({ buffer }) => buffer.length), [14400], "the stale audition must never be audible");

    holdNext = true;
    waits.push(renderImpulseResponse(pair(0.04), []));
    await nextTurn();
    player.update(pair(0.34), []);
    await new Promise((resolve) => setTimeout(resolve, 85));
    const updated = new Promise((resolve) => { onConvolver = resolve; });
    player.update(pair(0.44), []);
    assert.equal(convolvers.length, 1, "the current response stays attached while the replacement is waiting");
    release();
    assert.equal((await updated).buffer.length, 24000);
    assert.deepEqual(lengths, [3840, 14400, 4800, 24000], "rapid room edits should never render the superseded queued response");

    holdNext = true;
    waits.push(renderImpulseResponse(pair(0.065), []));
    await nextTurn();
    const stopped = player.play(pair(0.54), [], options);
    waits.push(stopped);
    await nextTurn();
    player.stop();
    assert.equal(await Promise.race([stopped, nextTurn().then(() => "still waiting")]), false);
    release();
    await Promise.all(waits);
    await nextTurn();
    assert.deepEqual(lengths, [3840, 14400, 4800, 24000, 6000], "stopping must retire a queued audition without starting a renderer");
  } finally {
    player.dispose();
    release?.();
    await Promise.allSettled(waits);
    globalThis.OfflineAudioContext = priorOffline;
    globalThis.AudioContext = priorAudio;
  }
});
