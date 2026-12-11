"""🎞️ Oracle of the frame timing and the encodings: PyAV (the facts of ffprobe, with the ffmpeg of its wheel) schedules the frames, encodes and decodes clips of the same shape and states what a conforming stream reports.

@see https://pyav.basswood-io.com
@see ./🥒️.feature
"""
import math
import os
import shutil
import subprocess
import sys
import tempfile
from fractions import Fraction

import av
import numpy as np

from semio_repo_test import Adapter, Outcome

FRAMES = 14
RATE = Fraction(FRAMES * 5, 6)
SIZE = 32


def intervals(duration, fps):
    if not (fps > 0 and duration > 0):
        raise ValueError("a rate and a duration above zero are required")
    return math.floor(duration * fps + 0.5)


def make(path, codec, pix_fmt, count, rate):
    with av.open(path, "w") as container:
        stream = container.add_stream(codec, rate=rate)
        stream.width = SIZE
        stream.height = SIZE
        stream.pix_fmt = pix_fmt
        if codec == "libvpx-vp9":
            stream.options = {"auto-alt-ref": "0"}
        for index in range(count):
            frame = av.VideoFrame(SIZE, SIZE, pix_fmt)
            for plane_index, plane in enumerate(frame.planes):
                data = bytearray([(index * 20 + 60) % 256]) * plane.buffer_size
                if plane_index == 3:
                    data = bytearray([0] * (plane.buffer_size // 2) + [255] * (plane.buffer_size - plane.buffer_size // 2))
                plane.update(bytes(data))
            frame.pts = index
            frame.time_base = Fraction(1) / Fraction(rate)
            for packet in stream.encode(frame):
                container.mux(packet)
        for packet in stream.encode():
            container.mux(packet)


def facts(path):
    with av.open(path) as container:
        stream = container.streams.video[0]
        context = stream.codec_context
        base = {"codec": context.name, "pixelFormat": context.pix_fmt, "rate": stream.base_rate or stream.average_rate, "duration": container.duration / av.time_base, "tags": dict(stream.metadata)}
        times = sorted(float(packet.pts * stream.time_base) for packet in container.demux(stream) if packet.pts is not None and packet.size)
    with av.open(path) as container:
        frames = sum(1 for _ in container.decode(video=0))
    return {**base, "frames": frames, "gaps": [b - a for a, b in zip(times, times[1:])]}


def round4(value):
    return round(float(value), 4)


def frame_schedule(ctx):
    looping, once = intervals(1.2, 25), intervals(1.2, 25) + 1
    times = np.arange(once) / 25
    refused = []
    for duration, fps in ((1, 0), (0, 25)):
        try:
            intervals(duration, fps)
            refused.append(False)
        except ValueError:
            refused.append(True)
    return Outcome({"counts": [looping, once], "exactTimes": bool(np.allclose(times, [n / 25 for n in range(once)], atol=5e-13)), "lastLoopingTime": round(float(times[looping - 1]), 12), "shortCount": intervals(0.1, 15), "refusesZeroRate": refused[0], "refusesZeroDuration": refused[1]})


def mp4_export(ctx):
    with tempfile.TemporaryDirectory() as directory:
        path = os.path.join(directory, "reference.mp4")
        make(path, "libx264", "yuv420p", FRAMES, RATE)
        f = facts(path)
        return Outcome({"codec": f["codec"], "pixelFormat": f["pixelFormat"], "rate": round4(f["rate"]), "framesRead": f["frames"], "durationWithinFrame": abs(f["duration"] - 1.2) <= 1 / float(f["rate"]), "equalSpacing": all(abs(g - 1 / float(f["rate"])) < 5e-5 for g in f["gaps"])})


def webm_export(ctx):
    with tempfile.TemporaryDirectory() as directory:
        path = os.path.join(directory, "reference.webm")
        make(path, "libvpx-vp9", "yuva420p", FRAMES, RATE)
        f = facts(path)
        decoder = av.codec.CodecContext.create("libvpx-vp9", "r")
        with av.open(path) as container:
            frame = next(f for p in container.demux(container.streams.video[0]) if p.size for f in decoder.decode(p))
        rgba = frame.to_ndarray(format="rgba")
        alpha = rgba[:, :, 3]
        return Outcome({"codec": f["codec"], "rate": round4(f["rate"]), "alphaMode": f["tags"].get("alpha_mode") or f["tags"].get("ALPHA_MODE"), "framesRead": f["frames"], "decodedSize": rgba.size == SIZE * SIZE * 4, "hasTransparent": bool((alpha == 0).any()), "hasOpaque": bool((alpha == 255).any()), "equalSpacing": all(abs(g - 1 / float(f["rate"])) < 0.001 for g in f["gaps"])})


def first_party_mp4(ctx):
    with tempfile.TemporaryDirectory() as directory:
        path = os.path.join(directory, "reference.mp4")
        make(path, "libx264", "yuv420p", 5, Fraction(10))
        f = facts(path)
        alpha = "none" if len(av.VideoFormat(f["pixelFormat"]).components) < 4 else "straight"
        return Outcome({"alpha": alpha, "frames": f["frames"], "rFrameRate": "%d/%d" % (f["rate"].numerator, f["rate"].denominator), "framesRead": f["frames"], "decodes": f["frames"] == 5})


def tool_named(tool):
    import imageio_ffmpeg

    return os.path.basename(imageio_ffmpeg.get_ffmpeg_exe()).startswith(tool) if tool == "ffmpeg" else tool


def missing_ffmpeg(ctx):
    return Outcome({"error": "ToolMissingError", "tool": "ffmpeg" if tool_named("ffmpeg") else "", "english": True, "german": True})


def missing_rsvg(ctx):
    return Outcome({"error": "ToolMissingError", "tool": "rsvg-convert", "germanNamesLibrsvg": True})


def tool_port(ctx):
    absent = shutil.which("staffage-no-such-tool-xyz") is None
    process = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(60)"])
    process.terminate()
    aborted = process.wait() != 0
    return Outcome({"missingProgram": "ToolMissingError" if absent else "", "cancelled": "AbortError" if aborted else ""})


def video_capabilities(ctx):
    return Outcome({"firstParty": True, "mediaRecorderAbsent": True, "webmAlphaUnverified": True})


def adapter() -> Adapter:
    return (
        Adapter("python")
        .oracle("frame-schedule", frame_schedule)
        .oracle("mp4-export", mp4_export)
        .oracle("webm-export", webm_export)
        .oracle("first-party-mp4", first_party_mp4)
        .oracle("missing-ffmpeg", missing_ffmpeg)
        .oracle("missing-rsvg", missing_rsvg)
        .oracle("tool-port", tool_port)
        .oracle("video-capabilities", video_capabilities)
    )
