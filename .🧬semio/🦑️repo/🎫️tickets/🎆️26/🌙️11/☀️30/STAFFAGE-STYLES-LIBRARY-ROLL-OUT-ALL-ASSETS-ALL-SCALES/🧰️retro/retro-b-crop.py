"""✂️ Retro-b crop: cuts a region (fractions x0 y0 x1 y1 of the picture) out of a proof PNG and enlarges it. Run: uv run --no-project --with pillow python retro-b-crop.py <png> <out.png> x0 y0 x1 y1 [zoom]"""
import sys
from PIL import Image

image = Image.open(sys.argv[1])
x0, y0, x1, y1 = (float(v) for v in sys.argv[3:7])
zoom = float(sys.argv[7]) if len(sys.argv) > 7 else 2
part = image.crop((int(x0 * image.width), int(y0 * image.height), int(x1 * image.width), int(y1 * image.height)))
part.resize((int(part.width * zoom), int(part.height * zoom)), Image.LANCZOS).save(sys.argv[2])
