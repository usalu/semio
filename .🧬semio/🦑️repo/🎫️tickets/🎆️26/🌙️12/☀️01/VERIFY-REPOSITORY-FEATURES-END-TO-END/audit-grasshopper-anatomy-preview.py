import hashlib
import json
from pathlib import Path
import sys

import av
import numpy as np


path = Path(sys.argv[1])
timing = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))["beats"]["Beat1_Anatomy"]
assert len(timing) == 24
seconds_spoken = sum(timing.values())

with av.open(str(path)) as media:
    assert len(media.streams.video) == len(media.streams.audio) == 1
    stream = media.streams.video[0]
    assert (stream.codec_context.name, stream.width, stream.height, stream.base_rate) == ("h264", 854, 480, 15)
    sample_hashes = set()
    video_frames = 0
    video_end = None
    for frame in media.decode(video=0):
        if video_end is not None:
            assert abs(frame.time - video_end) < 0.001
        if video_frames % 450 == 0:
            sample_hashes.add(hashlib.sha256(frame.to_ndarray(format="rgb24")[::8, ::8].tobytes()).hexdigest())
        video_frames += 1
        video_end = frame.time + 1 / float(stream.base_rate)
    assert video_end is not None
    assert video_frames >= 15 * seconds_spoken
    assert len(sample_hashes) >= 5

with av.open(str(path)) as media:
    stream = media.streams.audio[0]
    assert stream.codec_context.name == "aac"
    samples = voiced_samples = 0
    audio_end = 0.0
    active_intervals = set()
    for frame in media.decode(audio=0):
        signal = frame.to_ndarray().astype(float)
        if not frame.format.name.startswith(("flt", "dbl")):
            signal /= (1 << (frame.format.bits - 1))
        audible = np.count_nonzero(np.abs(signal) > 0.001)
        voiced_samples += audible
        samples += signal.size
        if audible:
            active_intervals.add(int(frame.time // 15))
        audio_end = frame.time + frame.samples / frame.sample_rate
    assert voiced_samples > stream.rate * 30
    assert len(active_intervals) >= 8
    assert abs(audio_end - video_end) < 0.25

with path.open("rb") as encoded:
    digest = hashlib.file_digest(encoded, "sha256").hexdigest()

print(json.dumps({
    "sha256": digest,
    "videoFrames": video_frames,
    "videoSeconds": round(video_end, 3),
    "audioSeconds": round(audio_end, 3),
    "voicedSampleFraction": round(voiced_samples / samples, 4),
    "activeFifteenSecondIntervals": len(active_intervals),
    "authoredClauses": len(timing),
    "authoredSpeechSeconds": round(seconds_spoken, 3),
}, indent=2))
