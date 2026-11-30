"""🖼️ Inline every approval SVG of one view into a single HTML grid and screenshot it with headless Chrome."""
import pathlib, subprocess, sys
root = pathlib.Path(__file__).parent / "🗑️generated" / "approval"
view, suffix = sys.argv[1], (sys.argv[2] if len(sys.argv) > 2 else "")
styles = ["realistic", "goofy", "aquarell", "manga", "futuristic", "retro"]
assets = ["standing-adult", "apple-tree", "domestic-cat", "cafe-chair", "city-car", "street-lamp"]
cell = lambda s, a: (lambda p: p.read_text() if p.exists() else "<p>missing</p>")(root / s / f"{a}-{view}{suffix}.svg")
rows = "".join(f"<tr><th>{a}</th>" + "".join(f"<td>{cell(s, a)}</td>" for s in styles) + "</tr>" for a in assets)
html = f"<html><body style='margin:0;background:#fff'><style>td{{width:300px;height:230px;border:1px solid #ccc;text-align:center}}td svg{{width:290px;height:220px}}th{{font:12px sans-serif}}</style><table><tr><th></th>{''.join(f'<th>{s}</th>' for s in styles)}</tr>{rows}</table></body></html>"
out = root.parent / f"sheet-{view}{suffix}.html"
out.write_text(html)
png = root.parent / f"sheet-{view}{suffix}.png"
subprocess.run(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "--headless=new", "--disable-gpu", f"--screenshot={png}", "--window-size=1960,1480", out.as_uri()], check=True, capture_output=True)
print(png)
