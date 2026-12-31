# Native octave audio

Early paths retain their six energy bands through causal fixed-state bandpass filters. Six independently seeded late-band streams use the same filter design and white-noise RMS normalization. The whole WAV renderer uses the incremental kernel; peak and output passes reset identical filter states.

Independent direct DFT tests check each filter response and compare early and late WAV spectra for rooms reflecting 125 Hz versus 4 kHz. Existing bounded incremental rendering and byte-exact equivalence tests pass. All 35 standalone Rust engine tests passed using rustc through repo tools exec.

An independent mathjs FFT probe compiled the Rust engine and rendered stereo WAVs from the shared acceptance fixture. Switching the reflective octave from 4 kHz to 125 Hz moved the low-to-high spectral balance by 64.57 and 64.94 dB in the early window, then by 62.80 and 63.87 dB in the late window for the left and right ears. Receipt 20261231T173317875Z-58629-8pufb0. [Fixture](octave-audio.fixture.json) [Probe](native-octave-probe.mjs)

In the optimized standalone engine, each measured 512-frame turn took at most 8 μs for the three fixture renders. All 94 turns for each one-second impulse together produced bytes identical to the whole renderer. Receipt 20261231T173516922Z-64316-8w78c2. The Hub playback and WAV artifact conversion use the same domain cursor constructor.
