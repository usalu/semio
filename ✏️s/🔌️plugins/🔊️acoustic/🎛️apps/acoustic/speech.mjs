const duration = 2.8;
const vowels = [
  [750, 1250, 2500],
  [450, 1800, 2700],
  [350, 2200, 3000],
  [600, 1450, 2500],
  [450, 1000, 2450],
  [700, 1600, 2600],
];
const pitches = [125, 120, 135, 125, 115, 130];

/** 🗣️ Produce a deterministic nonverbal speech-like acoustic test probe. */
export function synthesizeSpeechProbe(sampleRate) {
  if (!Number.isInteger(sampleRate) || sampleRate < 8000 || sampleRate > 192000) throw new RangeError("sample rate must be between 8000 and 192000 Hz");
  const samples = new Float32Array(Math.ceil(duration * sampleRate));
  const states = Array.from({ length: 3 }, () => [0, 0]);
  const coefficients = vowels.map((formants) =>
    formants.map((frequency, index) => {
      const radius = Math.exp((-Math.PI * [90, 130, 180][index]) / sampleRate);
      const omega = (2 * Math.PI * Math.min(frequency, sampleRate * 0.45)) / sampleRate;
      return [2 * radius * Math.cos(omega), radius * radius, 2 * (1 - radius) * Math.sin(omega)];
    }),
  );
  let phase = 0,
    seed = 97123,
    previous = 0;
  for (let i = 0; i < samples.length; i++) {
    const time = i / sampleRate;
    const syllable = Math.floor(time / 0.4);
    if (syllable >= vowels.length) break;
    const local = time - syllable * 0.4;
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    const white = seed / 2147483648 - 1;
    const noise = white - previous;
    previous = white;
    const burst = local >= 0.04 && local < 0.105 ? Math.sin((Math.PI * (local - 0.04)) / 0.065) ** 2 : 0;
    const voice = local >= 0.12 && local < 0.4 ? Math.sin((Math.PI * (local - 0.12)) / 0.28) ** 2 : 0;
    phase = (phase + pitches[syllable] / sampleRate) % 1;
    const excitation = (2 * phase - 1) * voice;
    let resonant = 0;
    for (let j = 0; j < 3; j++) {
      const [a, b, gain] = coefficients[syllable][j];
      const next = gain * excitation + a * states[j][0] - b * states[j][1];
      states[j][1] = states[j][0];
      states[j][0] = next;
      resonant += next * [1, 0.7, 0.35][j];
    }
    samples[i] = Math.max(-1, Math.min(1, resonant * 0.7 + noise * burst * 0.12));
  }
  return samples;
}
