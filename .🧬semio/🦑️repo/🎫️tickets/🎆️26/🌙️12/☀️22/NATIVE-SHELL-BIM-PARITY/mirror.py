"""🪞️ Copies only new or grown journal segments of the last day into ORIG, eight at a time, so a refresh stays short on a busy volume."""
import concurrent.futures, os, pathlib, sys, time
SOURCE, TARGET = pathlib.Path("/Volumes/semio-store/v1/origins"), pathlib.Path(os.environ["ORIG"])


def fetch(folder):
    copied = 0
    target = TARGET / folder.parent.name / "segments"
    target.mkdir(parents=True, exist_ok=True)
    names = sorted((entry.name for entry in os.scandir(folder) if entry.name.endswith(".jsonl")), reverse=True)
    for name in names:
        held, source = target / name, folder / name
        size = source.stat().st_size
        if held.exists() and held.stat().st_size == size:
            break
        held.write_bytes(source.read_bytes())
        copied += 1
    return copied


start = time.time()
with concurrent.futures.ThreadPoolExecutor(8) as pool:
    copied = sum(pool.map(fetch, SOURCE.glob("*/segments")))
print(f"{copied} segments in {time.time() - start:.1f} s")
