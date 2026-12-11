"""🎬️ Oracle of the playback clock: numpy recomputes frame = floor(t * fps + 1e-9), the loop wrap with numpy.mod, the hold of the last frame with numpy.clip and the schedule times with numpy.arange and numpy.linspace, without the owned clock or exporter.

@see https://numpy.org/doc/stable/reference/generated/numpy.floor.html
@see ./🥒️.feature
"""
import json
from pathlib import Path

import numpy as np

from semio_repo_test import Adapter, Outcome

FIXTURE = json.loads((Path(__file__).resolve().parent.parent.parent / "🧫️fixtures/🎬️playback-clock/🔣️.json").read_text(encoding="utf-8"))
MAX_FRAMES = 600


def digits(value):
    return float(f"{value:.12g}")


def frames(times, fps, count, duration, loop):
    times = np.asarray(times, dtype=float)
    if count <= 1 or not duration > 0:
        return np.zeros(times.shape, dtype=int)
    step = np.floor(times * fps + 1e-9).astype(int)
    if not loop:
        return np.clip(step, 0, count - 1)
    period = max(1, int(np.floor(duration * fps + 0.5)))
    return np.mod(step, period)


def schedule(duration, loop, fps):
    intervals = max(1, int(np.floor(duration * fps + 0.5)))
    count = intervals + (0 if loop else 1)
    rate = fps if abs(duration * fps - intervals) < 1e-9 else intervals / duration
    if count > MAX_FRAMES:
        intervals = MAX_FRAMES if loop else MAX_FRAMES - 1
        count, rate = MAX_FRAMES, intervals / duration
    return count, rate, intervals


def authored_frames(ctx):
    return Outcome([
        {"name": row["name"], "frames": [int(frames([s["t"]], row["fps"], row["count"], row["durationS"], row["loop"])[0]) for s in row["samples"]]}
        for row in FIXTURE["playback"]
    ])


def export_roundtrip(ctx):
    rows = []
    for row in FIXTURE["schedules"]:
        count, rate, intervals = schedule(row["durationS"], row["loop"], row["fps"])
        times = np.arange(count) / rate
        shown = frames(times, rate, count, row["durationS"], row["loop"])
        end = frames([row["durationS"] if row["loop"] else row["durationS"] * 3], rate, count, row["durationS"], row["loop"])[0]
        rows.append({"durationS": row["durationS"], "count": count, "fps": digits(rate), "identity": bool(np.array_equal(shown, np.arange(count))), "end": int(end)})
    return Outcome(rows)


def raw_and_cast_interval(ctx):
    rows = []
    for row in FIXTURE["schedules"]:
        if not row["durationS"] < 10:
            continue
        count, rate, intervals = schedule(row["durationS"], row["loop"], row["fps"])
        raw = np.arange(count) / rate
        spaced = np.linspace(0, row["durationS"], intervals + 1)[:count]
        rows.append({
            "durationS": row["durationS"], "count": count, "fps": digits(rate),
            "castEqualsRaw": count <= MAX_FRAMES, "evenlySpaced": bool(np.allclose(raw, spaced, rtol=0, atol=1e-12)),
            "endsOnDuration": (not row["loop"]) and bool(abs(np.arange(count)[-1] / rate - row["durationS"]) <= 1e-12),
            "wrapsToZero": row["loop"] and int(frames([row["durationS"]], rate, count, row["durationS"], True)[0]) == 0,
        })
    return Outcome(rows)


def pure_clock(ctx):
    rows = []
    for row in FIXTURE["playback"]:
        args = (row["fps"], row["count"], row["durationS"], row["loop"])
        seeked = frames(np.arange(400) / 24, *args)
        stepped = frames(np.cumsum(np.r_[0.0, np.full(399, 1 / 24)]), *args)
        rows.append({"name": row["name"], "equal": bool(np.array_equal(seeked, stepped)), "last": int(seeked[-1])})
    return Outcome(rows)


def adapter() -> Adapter:
    return Adapter("python").oracle("authored-frames", authored_frames).oracle("export-roundtrip", export_roundtrip).oracle("raw-and-cast-interval", raw_and_cast_interval).oracle("pure-clock", pure_clock)
