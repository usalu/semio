"""🪟️ Runs `paint-order.ts` for the slugs given (default: every asset script of this folder), five at once through `../slot.py`; extra flags such as `--write` are passed on."""
import pathlib, subprocess, sys
from concurrent.futures import ThreadPoolExecutor

HERE = pathlib.Path(__file__).resolve().parent
BUN = str(sorted(pathlib.Path.home().glob("Library/Caches/semio/runtimes/bun/*/bun"))[0])
flags = [a for a in sys.argv[1:] if a.startswith("--")]
slugs = [a for a in sys.argv[1:] if not a.startswith("--")] or sorted(p.stem for p in HERE.glob("*.py") if p.stem.startswith(("used-", "reclaimed-")))


def run(slug):
    done = subprocess.run([sys.executable, str(HERE.parent / "slot.py"), BUN, str(HERE / "paint-order.ts"), slug, *flags], capture_output=True, text=True)
    return (done.stdout if done.returncode == 0 else f"{slug} FAILED {done.stderr[-400:]}").strip()


with ThreadPoolExecutor(5) as pool:
    for text in pool.map(run, slugs):
        print(text, flush=True)
