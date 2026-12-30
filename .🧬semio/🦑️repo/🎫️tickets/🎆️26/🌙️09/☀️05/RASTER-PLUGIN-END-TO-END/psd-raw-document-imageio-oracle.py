import ctypes
import json
import struct
import sys
from pathlib import Path

core = ctypes.CDLL('/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation')
imageio = ctypes.CDLL('/System/Library/Frameworks/ImageIO.framework/ImageIO')
graphics = ctypes.CDLL('/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics')
pointer = ctypes.c_void_p
core.CFDataCreate.argtypes = [pointer, pointer, ctypes.c_long]
core.CFDataCreate.restype = pointer
core.CFRelease.argtypes = [pointer]
imageio.CGImageSourceCreateWithData.argtypes = [pointer, pointer]
imageio.CGImageSourceCreateWithData.restype = pointer
imageio.CGImageSourceCreateImageAtIndex.argtypes = [pointer, ctypes.c_size_t, pointer]
imageio.CGImageSourceCreateImageAtIndex.restype = pointer
graphics.CGImageGetWidth.argtypes = [pointer]
graphics.CGImageGetWidth.restype = ctypes.c_size_t
graphics.CGImageGetHeight.argtypes = [pointer]
graphics.CGImageGetHeight.restype = ctypes.c_size_t
graphics.CGColorSpaceCreateDeviceRGB.restype = pointer
graphics.CGBitmapContextCreate.argtypes = [pointer, ctypes.c_size_t, ctypes.c_size_t, ctypes.c_size_t, ctypes.c_size_t, pointer, ctypes.c_uint32]
graphics.CGBitmapContextCreate.restype = pointer


class Point(ctypes.Structure):
    _fields_ = [('x', ctypes.c_double), ('y', ctypes.c_double)]


class Size(ctypes.Structure):
    _fields_ = [('width', ctypes.c_double), ('height', ctypes.c_double)]


class Rect(ctypes.Structure):
    _fields_ = [('origin', Point), ('size', Size)]


graphics.CGContextDrawImage.argtypes = [pointer, Rect, pointer]
fixture = json.loads(Path(__file__).with_name('psd-raw-document-transition.json').read_text())
raw = bytes.fromhex(fixture['expected']['hex'])
if '--resource-record' in sys.argv:
    record = bytes.fromhex('3842494d03e8000000000002aabb')
    raw = raw[:30] + struct.pack('>I', len(record)) + record + raw[34:]
storage = ctypes.create_string_buffer(raw)
data = core.CFDataCreate(None, storage, len(raw))
source = imageio.CGImageSourceCreateWithData(data, None)
if not source:
    raise SystemExit('ImageIO did not recognize the PSD')
image = imageio.CGImageSourceCreateImageAtIndex(source, 0, None)
if not image:
    raise SystemExit('ImageIO could not decode the PSD')
width, height = graphics.CGImageGetWidth(image), graphics.CGImageGetHeight(image)
assert (width, height) == (fixture['input']['width'], fixture['input']['height'])
pixels = (ctypes.c_ubyte * (width * height * 4))()
space = graphics.CGColorSpaceCreateDeviceRGB()
context = graphics.CGBitmapContextCreate(pixels, width, height, 8, width * 4, space, 0x4001)
assert context
graphics.CGContextDrawImage(context, Rect(Point(0, 0), Size(width, height)), image)
actual = bytes(pixels)
expected = bytes(fixture['input']['rgba'])
rows = [expected[row * width * 4:(row + 1) * width * 4] for row in range(height)]
assert actual in (expected, b''.join(reversed(rows)))
for obj in (context, space, image, source, data):
    core.CFRelease(obj)
print('Apple ImageIO independently decoded the expected RGBA pixels')
