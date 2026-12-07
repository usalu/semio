"""👂 Count macOS filesystem notifications by workspace area without retaining individual paths."""

import argparse
from collections import Counter
import ctypes as c
import os
from pathlib import Path
import time


def area(path, home, workspace):
    if path == workspace or path.startswith(workspace + "/"):
        relative = path[len(workspace):].strip("/")
        if relative.startswith(".cache/"):
            fields = relative.split("/")
            return "workspace/" + "/".join(fields[:4 if fields[1] == "b" else 3])
        if relative.startswith(".git/"):
            return "workspace/.git"
        return "workspace/source"
    if path.startswith(home + "/.l/"):
        return "home/snapshot-lane" if "/s/" in path[len(home) + 4:] else "home/lane"
    return "outside-workspace"


def bind(library, name, result, *arguments):
    function = getattr(library, name)
    function.restype = result
    function.argtypes = arguments
    return function


def census(home, workspace, seconds):
    pointer = c.c_void_p
    callback_type = c.CFUNCTYPE(None, pointer, pointer, c.c_size_t, c.POINTER(c.c_char_p), c.POINTER(c.c_uint32), pointer)
    core = c.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
    events = c.CDLL("/System/Library/Frameworks/CoreServices.framework/CoreServices")
    make_string = bind(core, "CFStringCreateWithCString", pointer, pointer, c.c_char_p, c.c_uint32)
    make_array = bind(core, "CFArrayCreate", pointer, pointer, c.POINTER(pointer), c.c_long, pointer)
    release = bind(core, "CFRelease", None, pointer)
    run_loop = bind(core, "CFRunLoopGetCurrent", pointer)
    run = bind(core, "CFRunLoopRunInMode", c.c_int32, pointer, c.c_double, c.c_bool)
    make_stream = bind(events, "FSEventStreamCreate", pointer, pointer, callback_type, pointer, pointer, c.c_uint64, c.c_double, c.c_uint32)
    schedule = bind(events, "FSEventStreamScheduleWithRunLoop", None, pointer, pointer, pointer)
    start = bind(events, "FSEventStreamStart", c.c_bool, pointer)
    stop = bind(events, "FSEventStreamStop", None, pointer)
    invalidate = bind(events, "FSEventStreamInvalidate", None, pointer)
    free = bind(events, "FSEventStreamRelease", None, pointer)
    mode = pointer.in_dll(core, "kCFRunLoopDefaultMode")
    counts = Counter()
    discontinuities = 0

    @callback_type
    def received(_stream, _context, length, paths, flags, _ids):
        nonlocal discontinuities
        for index in range(length):
            counts[area(os.fsdecode(paths[index]), home, workspace)] += 1
            if flags[index] & 0x7:
                discontinuities += 1

    root = make_string(None, os.fsencode(home), 0x08000100)
    roots = make_array(None, (pointer * 1)(root), 1, None)
    stream = make_stream(None, received, None, roots, 2**64 - 1, 0.5, 0x12)
    if not stream:
        release(roots)
        release(root)
        raise RuntimeError("Could not create FSEvents stream")
    try:
        schedule(stream, run_loop(), mode)
        if not start(stream):
            raise RuntimeError("Could not start FSEvents stream")
        try:
            began = time.monotonic()
            status = run(mode, seconds, False)
            print(f"{sum(counts.values())} notifications in {time.monotonic() - began:.1f} s (run-loop result {status})")
            print(f"{discontinuities} notifications marked for rescan or dropped delivery")
            for name, count in counts.most_common(20):
                print(count, name)
        finally:
            stop(stream)
    finally:
        invalidate(stream)
        free(stream)
        release(roots)
        release(root)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--seconds", type=float, default=20)
    parser.add_argument("--workspace", type=Path, default=Path.cwd())
    arguments = parser.parse_args()
    census(str(Path.home().resolve()), str(arguments.workspace.resolve()), arguments.seconds)
