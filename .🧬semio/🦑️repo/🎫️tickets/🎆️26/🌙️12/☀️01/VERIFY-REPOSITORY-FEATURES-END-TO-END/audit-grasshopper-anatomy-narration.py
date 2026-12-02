"""🎙️ Match authored narration clips against the rendered sound without using the renderer's cue offsets."""

import json
from pathlib import Path
import sys

import av
import numpy as np


RATE = 4_000


def samples(path):
    """🎧️ Decode into a common, low-bandwidth mono PCM signal."""
    resampler = av.AudioResampler(format="fltp", layout="mono", rate=RATE)
    with av.open(str(path)) as media:
        frames = [result.to_ndarray()[0] for frame in media.decode(audio=0) for result in resampler.resample(frame)]
        frames.extend(result.to_ndarray()[0] for result in resampler.resample(None))
    return np.concatenate(frames).astype(np.float64)


def matches(audio, clauses):
    """🧮️ Locate each complete clip with normalized cross-correlation in authored order."""
    fft_size = 1 << (len(audio) + max(map(len, clauses)) - 2).bit_length()
    spectrum = np.fft.rfft(audio, fft_size)
    energy = np.concatenate(([0.0], np.cumsum(np.square(audio))))
    previous_end = 0
    for reference in clauses:
        start = max(0, previous_end - RATE // 25)
        stop = len(audio) - len(reference) + 1
        assert stop > start, "The rendered audio ended before the next clause could fit"
        products = spectrum * np.conj(np.fft.rfft(reference, fft_size))
        numerator = np.fft.irfft(products, fft_size)[start:stop]
        reference_energy = np.dot(reference, reference)
        track_energy = energy[start + len(reference):stop + len(reference)] - energy[start:stop]
        scores = numerator / np.sqrt(reference_energy * np.maximum(track_energy, reference_energy / 100))
        offset = int(np.argmax(scores))
        score = float(scores[offset])
        position = start + offset
        assert score > 0.90, f"No good match for clause at {position / RATE:.3f}s: {score:.4f}"
        previous_end = position + len(reference)
        yield {"start": round(position / RATE, 3), "correlation": round(score, 5)}


video, manifest = map(Path, sys.argv[1:3])
authored = json.loads(manifest.read_text(encoding="utf-8"))["beats"]["Beat1_Anatomy"]
wav_files = sorted((manifest.parent / "beat_1_clauses").glob("clause_*.wav"))
assert len(authored) == len(wav_files) == 24
limit = int(sys.argv[3]) if len(sys.argv) > 3 else len(authored)
assert 1 <= limit <= len(authored)
references = [samples(file) for file in wav_files[:limit]]
assert all(abs(len(reference) / RATE - duration) < 0.002 for reference, duration in zip(references, authored.values()))
decoded = matches(samples(video), references)
print(json.dumps(dict(zip(authored, decoded)), indent=2))
