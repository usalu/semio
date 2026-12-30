"""🩹️ Replaces one run of points in a ring file: `python fix.py <file in world/ or lakes.txt> '<old>' '<new>'`; the old run must occur exactly once."""
import pathlib, sys
path = pathlib.Path(__file__).resolve().parent / ("lakes.txt" if sys.argv[1] == "lakes.txt" else f"world/{sys.argv[1]}")
text = path.read_text()
assert text.count(sys.argv[2]) == 1, (sys.argv[1], sys.argv[2], text.count(sys.argv[2]))
path.write_text(text.replace(sys.argv[2], sys.argv[3]))
