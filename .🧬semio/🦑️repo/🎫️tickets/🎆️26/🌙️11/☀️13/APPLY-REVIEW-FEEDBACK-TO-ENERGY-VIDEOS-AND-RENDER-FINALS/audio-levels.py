"""Usage: audio-levels.py <video.mp4> <window-seconds>   prints the loudest and the silent share of the audio track in windows (PyAV + numpy)."""
import sys

import av
import numpy as np

path, window = sys.argv[1], float(sys.argv[2])
with av.open(path) as container:
    stream = container.streams.audio[0]
    samples = np.concatenate([frame.to_ndarray().astype(np.float32).reshape(-1) for frame in container.decode(audio=0)])
rate = stream.rate * stream.channels
step = int(window * rate)
rms = [float(np.sqrt(np.mean(samples[i:i + step] ** 2))) for i in range(0, len(samples), step) if len(samples[i:i + step])]
silent = sum(value < 1e-4 for value in rms)
print(f"{path}: {len(samples) / rate:.1f}s, {len(rms)} windows of {window:g}s, silent {silent}, peak rms {max(rms):.4f}")
