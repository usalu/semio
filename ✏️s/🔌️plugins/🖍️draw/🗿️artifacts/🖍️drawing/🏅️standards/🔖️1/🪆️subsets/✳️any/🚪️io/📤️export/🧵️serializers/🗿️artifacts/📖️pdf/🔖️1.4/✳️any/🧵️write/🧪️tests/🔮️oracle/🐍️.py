"""🔮️ Samples RGBA from each one-page PDF framed by its four-byte big-endian length."""
import sys

import pypdfium2 as pdfium
from pypdfium2 import raw


def sample(data: bytes) -> bytes:
    pixels = bytearray()
    with pdfium.PdfDocument(data) as document:
        if len(document) != 1:
            raise ValueError("expected one Draw PDF page")
        page = document[0]
        try:
            bitmap = page.render(scale=256, force_bitmap_format=raw.FPDFBitmap_BGRA)
            try:
                if (bitmap.width, bitmap.height) != (512, 256):
                    raise ValueError("unexpected Draw PDF raster extent")
                view = memoryview(bitmap.buffer).cast("B")
                for x in (128, 384):
                    offset = 128 * bitmap.stride + x * 4
                    blue, green, red, alpha = view[offset : offset + 4]
                    pixels.extend((red, green, blue, alpha))
            finally:
                bitmap.close()
        finally:
            page.close()
    return bytes(pixels)


def page(data: bytes, width: int, height: int) -> bytes:
    """🖼️ Renders the whole page at one pixel per unit as RGBA."""
    with pdfium.PdfDocument(data) as document:
        bitmap = document[0].render(scale=1, force_bitmap_format=raw.FPDFBitmap_BGRA)
        if (bitmap.width, bitmap.height) != (width, height):
            raise ValueError("unexpected Draw PDF raster extent")
        view = memoryview(bitmap.buffer).cast("B")
        pixels = bytearray()
        for y in range(height):
            for x in range(width):
                blue, green, red, alpha = view[y * bitmap.stride + x * 4 : y * bitmap.stride + x * 4 + 4]
                pixels.extend((red, green, blue, alpha))
        return bytes(pixels)


source = sys.stdin.buffer
extent = [int(value) for value in sys.argv[1:]]
while header := source.read(4):
    size = int.from_bytes(header, "big")
    if len(header) != 4 or not 0 < size <= 4_194_304:
        raise ValueError("invalid Draw PDF oracle frame")
    data = source.read(size)
    if len(data) != size:
        raise ValueError("truncated Draw PDF oracle frame")
    sys.stdout.buffer.write(page(data, *extent) if extent else sample(data))
