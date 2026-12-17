import ctypes
import os
import sys

cf = ctypes.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
io = ctypes.CDLL("/System/Library/Frameworks/ImageIO.framework/ImageIO")
cg = ctypes.CDLL("/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics")

def bind(lib, name, args, result):
    function = getattr(lib, name)
    function.argtypes, function.restype = args, result
    return function

ptr, size = ctypes.c_void_p, ctypes.c_size_t
url = bind(cf, "CFURLCreateFromFileSystemRepresentation", [ptr, ctypes.c_char_p, ctypes.c_long, ctypes.c_bool], ptr)
create = bind(io, "CGImageSourceCreateWithURL", [ptr, ptr], ptr)
count = bind(io, "CGImageSourceGetCount", [ptr], size)
image = bind(io, "CGImageSourceCreateImageAtIndex", [ptr, size, ptr], ptr)
provider = bind(cg, "CGImageGetDataProvider", [ptr], ptr)
copy_data = bind(cg, "CGDataProviderCopyData", [ptr], ptr)
length = bind(cf, "CFDataGetLength", [ptr], ctypes.c_long)
pointer = bind(cf, "CFDataGetBytePtr", [ptr], ctypes.POINTER(ctypes.c_ubyte))
stride = bind(cg, "CGImageGetBytesPerRow", [ptr], size)
release = bind(cf, "CFRelease", [ptr], None)
path = os.fsencode(os.path.abspath(sys.argv[1]))
source_url = url(None, path, len(path), False)
source = create(source_url, None)
assert source and count(source) == 2
for index, expected in enumerate(([255, 0, 0, 255], [0, 0, 255, 255])):
    frame = image(source, index, None)
    assert frame and stride(frame) == 8
    data = copy_data(provider(frame))
    pixels = bytes(ctypes.string_at(pointer(data), length(data)))
    assert pixels == bytes(expected * 4), (index, list(pixels))
    release(data)
    release(frame)
release(source)
release(source_url)
print("ImageIO decoded both APNG frames and exact RGBA")
