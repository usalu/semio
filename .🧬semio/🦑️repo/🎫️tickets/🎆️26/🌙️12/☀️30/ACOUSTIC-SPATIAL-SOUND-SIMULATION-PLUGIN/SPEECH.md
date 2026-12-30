# Speech-like test probe

The built-in speech preset uses a repeatable, 2.8-second procedural signal. A voiced sawtooth excitation drives three damped vowel-formant resonators, with six formant configurations and pitch values. Short seeded high-frequency noise transients approximate consonant attacks; a silent tail separates loop repetitions. No recorded voice, external service, or runtime dependency is used.

The probe contains nonverbal speech-like sounds, not spoken words or a calibrated speech-intelligibility test. It is suitable for comparing the subjective effect of room responses, not measuring intelligibility. Tests cover determinism, finite bounded samples, duration, silence, voiced periodicity, transient noise, and independently computed FFT formant emphasis.
