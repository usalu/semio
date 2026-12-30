const MAX_FRAMES = 524288;

function peak(channel) {
  let maximum = 0;
  for (const sample of channel) {
    if (!Number.isFinite(sample)) throw new RangeError("Impulse samples must be finite.");
    maximum = Math.max(maximum, Math.abs(sample));
  }
  return maximum;
}

function transform(real, imaginary) {
  const size = real.length;
  for (let index = 1, reversed = 0; index < size; index++) {
    let bit = size >> 1;
    while (reversed & bit) {
      reversed ^= bit;
      bit >>= 1;
    }
    reversed ^= bit;
    if (reversed > index) {
      const first = real[index];
      real[index] = real[reversed];
      real[reversed] = first;
    }
  }

  for (let length = 2; length <= size; length *= 2) {
    const half = length / 2;
    const angle = -2 * Math.PI / length;
    const cosine = Math.cos(angle), sine = Math.sin(angle);
    for (let first = 0; first < size; first += length) {
      let x = 1, y = 0;
      for (let offset = 0; offset < half; offset++) {
        const a = first + offset, b = a + half;
        const re = x * real[b] - y * imaginary[b];
        const im = x * imaginary[b] + y * real[b];
        real[b] = real[a] - re;
        imaginary[b] = imaginary[a] - im;
        real[a] += re;
        imaginary[a] += im;
        const nextReal = x * cosine - y * sine;
        y = x * sine + y * cosine;
        x = nextReal;
      }
    }
  }
}

function bandRanges(sampleRate, resolutionHz, size) {
  const ranges = [];
  const halfBand = 2 ** (1 / 12);
  for (let index = -30; index <= 24; index++) {
    const frequencyHz = 1000 * 2 ** (index / 6);
    const low = frequencyHz / halfBand;
    if (low > sampleRate / 2) break;
    const first = Math.max(1, Math.ceil(low / resolutionHz));
    const last = Math.min(size / 2, Math.ceil(frequencyHz * halfBand / resolutionHz) - 1);
    ranges.push({ frequencyHz, first, last });
  }
  return ranges;
}

function channelLevels(channel, scale, real, imaginary, ranges) {
  if (scale === 0) return ranges.map(() => null);
  real.fill(0);
  imaginary.fill(0);
  for (let index = 0; index < channel.length; index++) real[index] = channel[index] / scale;
  transform(real, imaginary);
  const amplitudeDb = 20 * Math.log10(scale);
  return ranges.map(({ first, last }) => {
    let peak = 0, power = 0;
    for (let index = first; index <= last; index++) {
      const magnitude = Math.hypot(real[index], imaginary[index]);
      if (magnitude > peak) {
        power = power * (peak / magnitude) ** 2 + 1;
        peak = magnitude;
      } else if (peak > 0) {
        power += (magnitude / peak) ** 2;
      }
    }
    return peak > 0 ? 20 * Math.log10(peak) + 10 * Math.log10(power / (last - first + 1)) + amplitudeDb : null;
  });
}

/** 🎛️ Averages positive-bin power over one-sixth-octave bands, in dB relative to unity. */
export function analyzeFrequencyResponse(left, right, sampleRate, onProgress = () => {}) {
  const length = left?.length;
  if (!Number.isInteger(length) || length < 2 || length > MAX_FRAMES || right?.length !== length
    || !Number.isFinite(sampleRate) || sampleRate < 8000 || sampleRate > 192000) {
    throw new RangeError("Invalid stereo impulse length or sample rate.");
  }
  const leftPeak = peak(left), rightPeak = peak(right);
  const size = 2 ** Math.ceil(Math.log2(length));
  const resolutionHz = sampleRate / size;
  const ranges = bandRanges(sampleRate, resolutionHz, size);
  const real = new Float64Array(size), imaginary = new Float64Array(size);
  const leftLevels = channelLevels(left, leftPeak, real, imaginary, ranges);
  onProgress(0.6);
  const rightLevels = channelLevels(right, rightPeak, real, imaginary, ranges);
  onProgress(0.95);
  const bands = ranges.map(({ frequencyHz }, index) => ({
    frequencyHz,
    leftDb: leftLevels[index],
    rightDb: rightLevels[index],
  }));
  return { sampleRate, resolutionHz, bands };
}
