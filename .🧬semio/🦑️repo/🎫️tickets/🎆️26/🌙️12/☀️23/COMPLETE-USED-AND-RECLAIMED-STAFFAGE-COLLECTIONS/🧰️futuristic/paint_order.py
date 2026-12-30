"""🪟️ Ranks the shapes of a rendition that `Plant.finish` has just written by what really hides what in its own 3D body (`paint-order.ts`); call it as the last line of an asset script, after `fine_lines`."""
import pathlib
import subprocess

import engine

HERE = pathlib.Path(__file__).resolve().parent


def paint_order(plant):
    """🪟️ Rewrites the `z` of every 2D shape and prints the visible area that keeps a wrong swatch."""
    file = engine.rendition(plant.fig.folder, "futuristic")[1]
    bun = sorted(pathlib.Path.home().glob("Library/Caches/semio/runtimes/bun/*/bun"))[0]
    subprocess.run([str(bun), str(HERE / "paint-order.ts"), plant.fig.asset["id"], "--write", "--file", str(file)], check=True)
