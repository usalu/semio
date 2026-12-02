"""🎞️ Lays PNGs of 🗑️generated/futuristic/b side by side into strip.png: python3 🎞️strip-b.py <width> <height> <cell width> <png>…"""
import os, subprocess, sys
G = os.path.realpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "🗑️generated", "futuristic", "b"))
w, h, cell, *names = sys.argv[1:]
html = "<html><body style='margin:0;background:#fff'>" + "".join(f"<div style='display:inline-block;width:{cell}px;vertical-align:top'><img src='{n}' style='width:{cell}px'></div>" for n in names) + "</body></html>"
open(os.path.join(G, "strip.html"), "w").write(html)
subprocess.run(["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "--headless=new", "--disable-gpu", "--hide-scrollbars", f"--window-size={w},{h}", "--screenshot=" + os.path.join(G, "strip.png"), "file://" + os.path.join(G, "strip.html")], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
