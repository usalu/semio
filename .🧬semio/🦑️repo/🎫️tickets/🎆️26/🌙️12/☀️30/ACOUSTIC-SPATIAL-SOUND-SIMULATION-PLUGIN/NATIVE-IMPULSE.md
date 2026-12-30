# Native stereo impulse response

The dependency-free Rust `impulse::render_wav` renders a selected source/listener pair to stereo PCM16 WAV at 24 kHz. Options limit duration to 0.1–4 seconds and choose the diffuse tail; maximum output is 384,044 bytes. Inputs are scene-validated and no files are written.

Direct and specular path energies become impulses with direction-dependent interaural delays based on an 8.75 cm head radius and a simple far-ear attenuation. Receiver heading rotates this frame. Per-band exponential tail energies feed deterministic, unfiltered independent stereo noise; it is an approximation and does not model HRTFs or frequency-dependent head diffraction. Both channels receive one shared peak scaling if needed.

The standalone Rust suite passed 12/12 tests, including RIFF size, four-second bound, deterministic output, heading reversal, an independently calculated floor-reflection arrival, and a nonzero diffuse tail. Full native media integration remains separate.

Independent PCM check: a temporary Rust harness called the real renderer with a fully absorbing room and an off-centre source at receiver headings 0° and 180°. Python’s separate `wave` reader decoded both as uncompressed stereo, 24 kHz, 16-bit, 2,400 frames. At 0°, first nonzero left/right frames were 12/0 and normalized peaks were 0.106506/0.282074; at 180°, every decoded channel sample swapped exactly. The registered FFmpeg tool could not run because FFmpeg is not installed. No engine defect was found.

The Rust `ImpulseCursor` performs a peak scan followed by an output scan, bounded to 4,096 frame evaluations and 16,384 output bytes per call. It stores fixed-size state without owning heap memory; a caller-buffer interface and owned-chunk interface are available. The constructor performs bounded scene/pair preparation and temporarily allocates. Thirteen standalone tests passed, including arbitrary one-byte chunks and peak normalization. A separate nested harness checked full four-second output with mixed material bands and found exact equivalence with the whole renderer: 384,044 bytes, 192,000 work frames, 4,152-byte inline cursor on this target, and no drop glue.
