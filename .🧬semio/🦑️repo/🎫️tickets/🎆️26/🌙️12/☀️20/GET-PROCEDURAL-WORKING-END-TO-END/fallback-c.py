"""📊️ One line per run of a variant C case file: `fallback-c.py <jsonl>`; fitted = the whole drawing spans 300 to 625 px of the 648 px pane."""
import json, sys

for line in open(sys.argv[1]):
    row = json.loads(line)
    after = row.get("after") or {}
    shape = after.get("shape") or {}
    fitted = bool(shape) and 300 <= shape.get("width", 0) <= 625
    extra = {key: row[key] for key in ("fittedScale", "wheelScale", "afterScale", "drawnBeforeFit", "wheeledWidth", "button", "fittedWidth") if key in row}
    print(row["run"], f"value={after.get('value')} vector={after.get('vector')} drawn={after.get('drawn')} fitted={fitted if row['editor'] == '2d' else '-'} computing={after.get('computing')} size={shape.get('width')}x{shape.get('height')} extension-failure={any('could not be computed' in n for n in after.get('notices', []))} {extra or ''} {row.get('error', '')}")
