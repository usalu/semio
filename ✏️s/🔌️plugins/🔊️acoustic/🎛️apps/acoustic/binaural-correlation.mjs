const OCTAVE_CENTERS = [125, 250, 500, 1000, 2000, 4000];
const EARLY_SECONDS = 0.08;
const LAG_SECONDS = 0.001;
const WINDOW_FLOOR = 1e-12;
const CORRELATION_TIE = 1e-12;

function scaled(channel) {
  let peak = 0;
  for (const sample of channel) {
    if (!Number.isFinite(sample)) throw new RangeError("Impulse samples must be finite.");
    peak = Math.max(peak, Math.abs(sample));
  }
  return peak ? Float64Array.from(channel, (value) => value / peak) : new Float64Array(channel.length);
}

function butterworth(cutoff, rate, highpass) {
  const phase = 2 * Math.PI * cutoff / rate;
  const cosine = Math.cos(phase);
  const alpha = Math.sin(phase) / Math.SQRT2;
  const normalized = 1 / (1 + alpha);
  const b0 = (1 + (highpass ? cosine : -cosine)) * 0.5 * normalized;
  return { b0, b1: (highpass ? -2 : 2) * b0, a1: -2 * cosine * normalized, a2: (1 - alpha) * normalized };
}

function filterOctave(input, output, high, low) {
  let high1 = 0, high2 = 0, low1 = 0, low2 = 0;
  for (let frame = 0; frame < input.length; frame++) {
    const sample = input[frame];
    const intermediate = high.b0 * sample + high1;
    high1 = high.b1 * sample - high.a1 * intermediate + high2;
    high2 = high.b0 * sample - high.a2 * intermediate;
    const value = low.b0 * intermediate + low1;
    low1 = low.b1 * intermediate - low.a1 * value + low2;
    low2 = low.b0 * intermediate - low.a2 * value;
    output[frame] = value;
  }
}

function windowEnergy(left, right, start, end) {
  let earLeft = 0, earRight = 0;
  for (let frame = start; frame < end; frame++) {
    earLeft += left[frame] ** 2;
    earRight += right[frame] ** 2;
  }
  return [earLeft, earRight];
}

function windowDot(left, right, first, last, lag) {
  let value = 0;
  for (let frame = first; frame < last; frame++) value += left[frame] * right[frame + lag];
  return value;
}

function estimates(left, right, start, split, end, rate) {
  const earlyEnergy = windowEnergy(left, right, start, split);
  const lateEnergy = windowEnergy(left, right, split, end);
  const total = earlyEnergy.map((energy, ear) => energy + lateEnergy[ear]);
  const norms = [earlyEnergy, lateEnergy, total].map(([l, r]) =>
    l > WINDOW_FLOOR * total[0] && r > WINDOW_FLOOR * total[1] ? Math.sqrt(l) * Math.sqrt(r) : 0
  );
  const peaks = [null, null, null];
  if (!norms[2]) return { early: null, late: null, full: null };

  function consider(lag) {
    const lower = Math.max(0, -lag), upper = Math.max(0, lag);
    const early = windowDot(left, right, start + lower, split - upper, lag);
    const late = windowDot(left, right, split + lower, end - upper, lag);
    const crossFirst = lag < 0 ? Math.max(split, start - lag) : Math.max(start, split - lag);
    const crossLast = lag < 0 ? Math.min(end, split - lag) : Math.min(split, end - lag);
    const dot = [early, late, early + late + windowDot(left, right, crossFirst, crossLast, lag)];
    for (let window = 0; window < peaks.length; window++) {
      if (!norms[window]) continue;
      const coefficient = Math.min(1, Math.abs(dot[window]) / norms[window]);
      if (!peaks[window] || coefficient > peaks[window].coefficient + CORRELATION_TIE) {
        peaks[window] = { coefficient, lagSeconds: lag / rate };
      }
    }
  }

  consider(0);
  const limit = Math.floor(rate * LAG_SECONDS);
  for (let lag = 1; lag <= limit; lag++) {
    consider(-lag);
    consider(lag);
  }
  const [early, late, full] = peaks;
  return { early, late, full };
}

/** 🎧 Computes absolute interaural correlation for the modeled audible impulse response. */
export function analyzeBinauralCorrelation(left, right, sampleRate, onsetSeconds, onProgress = () => {}) {
  const length = left?.length;
  const start = Math.round(onsetSeconds * sampleRate);
  if (!Number.isInteger(length) || length < 2 || length > 524288 || right?.length !== length
    || !Number.isFinite(sampleRate) || sampleRate < 8000 || sampleRate > 192000
    || !Number.isFinite(onsetSeconds) || onsetSeconds < 0 || start >= length) {
    throw new RangeError("Invalid binaural impulse length, sample rate or onset.");
  }
  const bands = [];
  const centers = OCTAVE_CENTERS.filter((center) => center * Math.SQRT2 < sampleRate / 2);
  const reference = [scaled(left), scaled(right)];
  const output = [new Float64Array(length), new Float64Array(length)];
  const split = Math.min(length, start + Math.round(EARLY_SECONDS * sampleRate));
  function append(frequencyHz, channels) {
    bands.push({ frequencyHz, ...estimates(...channels, start, split, length, sampleRate) });
    onProgress(0.25 + 0.7 * bands.length / (centers.length + 1));
  }
  append(null, reference);
  for (const center of centers) {
    const high = butterworth(center / Math.SQRT2, sampleRate, true);
    const low = butterworth(center * Math.SQRT2, sampleRate, false);
    filterOctave(reference[0], output[0], high, low);
    filterOctave(reference[1], output[1], high, low);
    append(center, output);
  }
  return { sampleRate, onsetSeconds: start / sampleRate, durationSeconds: (length - start) / sampleRate, bands };
}
