"""🖼️ Feed real Draw Viewer raster source pairs through the funded directory parser."""
from pathlib import Path
from unittest.mock import patch
import os

ticket = Path(__file__).resolve().parent
captured = ticket / "🗑️generated/draw-wire-capture-dec13/raster.json"
assert captured.is_file()
os.environ["DRAW_VIEWER_RASTER_WITNESS"] = str(captured)
source = ticket / "check-canvas-raster-source-sequence-dec13.py"
body = source.read_text()
read_text = Path.read_text

def insert_once(text, anchor, replacement):
    assert text.count(anchor) == 1, anchor
    return text.replace(anchor, replacement, 1)

def instrumented_read(path, *args, **kwargs):
    text = read_text(path, *args, **kwargs)
    if path != ticket / "check-canvas-raster-source-sequence-dec13.rs":
        return text
    start = text.index("#[test]\nfn strict_pairs_sort_and_take_only_after_source_close")
    stop = text.index("\n#[test]", start + len("#[test]"))
    case = text[start:stop].replace("strict_pairs_sort_and_take_only_after_source_close",
                                   "draw_viewer_raster_witness", 1)
    start = case.index(" let raw=")
    stop = case.index("let mut expected", start)
    case = case[:start] + """ let witness = std::fs::read_to_string(std::env::var("DRAW_VIEWER_RASTER_WITNESS").unwrap()).unwrap();
 let raw = witness.as_str();
 """ + case[stop:]
    case = insert_once(case, 'assert_eq!(pairs.capacity(),4);assert!(pairs.binary_search_by(|p|p.0.as_str().cmp("aa")).is_ok());',
                      'assert_eq!(pairs.capacity(),expected.len());assert!(!pairs.is_empty());')
    return text + "\n" + case

with patch.object(Path, "read_text", instrumented_read):
    exec(compile(body, str(source), "exec"), {"__name__": "__main__", "__file__": str(source)})
