"""🗂️ Retro-b stack: lays several proof PNGs under each other at one width for review. Run: uv run --no-project --with pillow python retro-b-stack.py <out.png> <width> <png>…"""
import sys
from PIL import Image

width = int(sys.argv[2])
images = [Image.open(path).convert("RGB") for path in sys.argv[3:]]
images = [image.resize((width, int(image.height * width / image.width)), Image.LANCZOS) for image in images]
sheet = Image.new("RGB", (width, sum(image.height for image in images)), "#888888")
y = 0
for image in images:
    sheet.paste(image, (0, y))
    y += image.height
sheet.save(sys.argv[1])
