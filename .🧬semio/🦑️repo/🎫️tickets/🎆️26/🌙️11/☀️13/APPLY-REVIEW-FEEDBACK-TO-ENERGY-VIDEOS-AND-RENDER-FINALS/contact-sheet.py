"""Usage: contact-sheet.py <video.mp4> <out.png> <count> [columns]   samples <count> evenly spaced frames (PyAV) into one sheet with the timestamp written on every tile (Pillow)."""
import sys

import av
from PIL import Image, ImageDraw

video, out, count = sys.argv[1], sys.argv[2], int(sys.argv[3])
columns = int(sys.argv[4]) if len(sys.argv) > 4 else 3
tile = (960, 540)
with av.open(video) as container:
    stream = container.streams.video[0]
    seconds = float(container.duration) / av.time_base
    images = []
    for index in range(count):
        target = seconds * (index + 0.5) / count
        container.seek(int(target * av.time_base), backward=True)
        for frame in container.decode(video=0):
            if float(frame.pts * stream.time_base) >= target - 1e-3:
                image = frame.to_image().resize(tile)
                ImageDraw.Draw(image).text((8, 8), f"{int(target // 60)}:{int(target % 60):02d}", fill=(255, 255, 0))
                images.append(image)
                break
rows = (len(images) + columns - 1) // columns
sheet = Image.new("RGB", (tile[0] * columns, tile[1] * rows))
for position, image in enumerate(images):
    sheet.paste(image, ((position % columns) * tile[0], (position // columns) * tile[1]))
sheet.save(out)
print(out, sheet.size, f"{seconds:.0f}s")
