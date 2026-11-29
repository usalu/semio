"""Usage: frames.py <video.mp4> <out-dir> <stem> <seconds>...   writes <out-dir>/<stem>-<seconds>.png for each time (PyAV, no ffmpeg binary) and prints the stream facts."""
import sys
from pathlib import Path

import av

video, out, stem, *times = sys.argv[1:]
Path(out).mkdir(parents=True, exist_ok=True)
with av.open(video) as container:
    stream = container.streams.video[0]
    audio = container.streams.audio[0] if container.streams.audio else None
    seconds = float(container.duration) / av.time_base
    print(f"{video}: {stream.width}x{stream.height} {float(stream.average_rate):g}fps {seconds:.1f}s audio={'none' if audio is None else f'{audio.codec_context.name} {audio.rate}Hz'}")
    for value in times:
        target = float(value)
        container.seek(int(target * av.time_base), backward=True)
        for frame in container.decode(video=0):
            if float(frame.pts * stream.time_base) >= target - 1e-3:
                frame.to_image().save(Path(out) / f"{stem}-{int(target):05d}.png")
                break
