"""🖼️ Joins the sheets of one review folder into board.png (2000 px wide, four columns): `python board.py <folder>`."""
import pathlib, sys
from PIL import Image, ImageDraw

folder = pathlib.Path(sys.argv[1])
sheets = [p for p in sorted(folder.glob("*.png")) if p.name != "board.png"]
width, height, columns = 500, 335, 4
board = Image.new("RGB", (width * columns, height * -(-len(sheets) // columns)), "white")
for index, path in enumerate(sheets):
    image = Image.open(path).convert("RGB")
    image.thumbnail((width - 6, height - 18))
    x, y = index % columns * width, index // columns * height
    board.paste(image, (x + 3, y + 15))
    ImageDraw.Draw(board).text((x + 4, y + 2), path.stem, fill="red")
board.save(folder / "board.png")
