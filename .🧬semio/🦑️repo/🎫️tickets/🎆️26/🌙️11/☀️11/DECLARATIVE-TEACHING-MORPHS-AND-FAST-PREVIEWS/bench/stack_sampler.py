"""📊 Statistical profile of the main thread: every `interval` seconds the stack is sampled; the aggregate (inclusive counts per `file:function`, plus the 25 hottest leaf stacks) is written at exit. Ticket-local; used by run_scene*.py."""
import atexit
import collections
import json
import sys
import threading
import time
from pathlib import Path


def start(path, interval=0.5):
    main = threading.main_thread().ident
    inclusive, leaves, samples = collections.Counter(), collections.Counter(), [0]
    stop = threading.Event()

    def loop():
        while not stop.is_set():
            frame = sys._current_frames().get(main)
            stack = []
            while frame:
                code = frame.f_code
                stack.append(f"{Path(code.co_filename).name}:{code.co_name}:{frame.f_lineno}")
                frame = frame.f_back
            if stack:
                samples[0] += 1
                for name in {entry.rsplit(":", 1)[0] for entry in stack}:
                    inclusive[name] += 1
                leaves[" < ".join(stack[:6])] += 1
            stop.wait(interval)

    threading.Thread(target=loop, daemon=True).start()

    def write():
        stop.set()
        Path(path).write_text(json.dumps({"samples": samples[0], "interval_s": interval, "inclusive": inclusive.most_common(80), "leaf_stacks": leaves.most_common(25)}, indent=1, ensure_ascii=False), encoding="utf-8")

    atexit.register(write)
    return write
