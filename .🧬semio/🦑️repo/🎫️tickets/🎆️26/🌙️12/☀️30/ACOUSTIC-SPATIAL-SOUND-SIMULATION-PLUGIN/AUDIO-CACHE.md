# Shared impulse cache

The serialized offline queue retains up to eight completed stereo impulse buffers and at most 32 MiB. Its key covers the ordered direct paths, reflections and late bands, band frequencies, heading, mode, sample rate and offline context constructor. Cancellation is checked before looking up a completed response and after rendering; cancelled renders are not admitted. Playback, spectrum analysis and WAV export share the same bounded cache. Browser HRTF output remains implementation-dependent; this cache makes repeated same-input operations in one tab use the same rendered buffer.

The audio test suite passed 13 tests (`20261230T081617198Z-6619-cnxh45`), including A→B→A reuse, WAV identity, live convolver reuse, key changes, backend and sample-rate isolation, eviction, and queued and in-flight cancellation.
