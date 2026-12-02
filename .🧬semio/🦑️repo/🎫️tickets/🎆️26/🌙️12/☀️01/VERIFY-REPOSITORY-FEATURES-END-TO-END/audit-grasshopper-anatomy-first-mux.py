import importlib
from pathlib import Path
import sys

import av
import numpy as np


root = next(path for path in Path(__file__).resolve().parents if (path / "🧰️framework").is_dir())
sys.path.insert(0, str(root))
speech = importlib.import_module("🎓️teaching.🏛️architecture.⚡️energy.🏗️authoring.🔊️speech.🐍️")
clip, recording, output = map(Path, sys.argv[1:])
speech.mux_scene_audio(clip, recording, output, fps=15)


def video_details(path):
    with av.open(str(path)) as media:
        stream = media.streams.video[0]
        assert (stream.width, stream.height, stream.average_rate) == (854, 480, 15)
        frames = [frame.time for frame in media.decode(video=0)]
        return stream.codec_context.name, len(frames), frames[-1] + 1 / 15


def audio_samples(path):
    with av.open(str(path)) as media:
        stream = media.streams.audio[0]
        resampler = av.AudioResampler(format="fltp", layout="mono", rate=44100)
        parts = [frame.to_ndarray().ravel() for item in media.decode(audio=0) for frame in resampler.resample(item)]
        parts.extend(frame.to_ndarray().ravel() for frame in resampler.resample(None))
        return stream.codec_context.name, np.concatenate(parts)


_, input_frames, input_video = video_details(clip)
video_codec, output_frames, output_video = video_details(output)
_, input_audio = audio_samples(recording)
audio_codec, output_audio = audio_samples(output)
correlation = np.corrcoef(input_audio, output_audio[:len(input_audio)])[0, 1]
assert video_codec == "h264" and audio_codec == "aac"
assert output_frames >= input_frames and output_video >= input_video
assert len(output_audio) >= len(input_audio) and correlation > 0.97
assert abs(output_video - len(output_audio) / 44100) < 0.15
print(f"Verified the first scene mux: {output_frames} H.264 frames, {len(output_audio) / 44100:.3f}s AAC, narration correlation {correlation:.5f}")
