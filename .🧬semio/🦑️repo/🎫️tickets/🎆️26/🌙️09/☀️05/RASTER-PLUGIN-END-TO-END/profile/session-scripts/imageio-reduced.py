"""🔬️ Records how macOS ImageIO decodes the decoder's JPEG fixtures at 1/2, 1/4 and 1/8, as an independent
witness of reduced decoding.

usage: python3 -I imageio-reduced.py <fixtures.json> <out.json>"""
import base64,ctypes as C,hashlib,json,sys
cf=C.CDLL('/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation')
cg=C.CDLL('/System/Library/Frameworks/CoreGraphics.framework/CoreGraphics')
io=C.CDLL('/System/Library/Frameworks/ImageIO.framework/ImageIO')
P=C.c_void_p
def fn(lib,name,res,*args):
    f=getattr(lib,name); f.restype=res; f.argtypes=list(args); return f
data_create=fn(cf,'CFDataCreate',P,P,C.c_char_p,C.c_long)
number=fn(cf,'CFNumberCreate',P,P,C.c_int,P)
dictionary=fn(cf,'CFDictionaryCreate',P,P,C.POINTER(P),C.POINTER(P),C.c_long,P,P)
release=fn(cf,'CFRelease',None,P)
source=fn(io,'CGImageSourceCreateWithData',P,P,P)
image_at=fn(io,'CGImageSourceCreateImageAtIndex',P,P,C.c_size_t,P)
width=fn(cg,'CGImageGetWidth',C.c_size_t,P); height=fn(cg,'CGImageGetHeight',C.c_size_t,P)
space_of=fn(cg,'CGImageGetColorSpace',P,P); model=fn(cg,'CGColorSpaceGetModel',C.c_int,P)
device_rgb=fn(cg,'CGColorSpaceCreateDeviceRGB',P)
context=fn(cg,'CGBitmapContextCreate',P,P,C.c_size_t,C.c_size_t,C.c_size_t,C.c_size_t,P,C.c_uint32)
class Point(C.Structure): _fields_=[('x',C.c_double),('y',C.c_double)]
class Size(C.Structure): _fields_=[('w',C.c_double),('h',C.c_double)]
class Rect(C.Structure): _fields_=[('origin',Point),('size',Size)]
draw=fn(cg,'CGContextDrawImage',None,P,Rect,P)
key=P.in_dll(io,'kCGImageSourceSubsampleFactor')
keys=C.addressof(C.c_char.in_dll(cf,'kCFTypeDictionaryKeyCallBacks'));values=C.addressof(C.c_char.in_dll(cf,'kCFTypeDictionaryValueCallBacks'))
def decode(bytes_,factor):
    src=source(data_create(None,bytes_,len(bytes_)),None)
    value=C.c_int32(factor)
    options=dictionary(None,(P*1)(key),(P*1)(number(None,3,C.byref(value))),1,keys,values)
    image=image_at(src,0,options)
    if not image: return None
    w,h=width(image),height(image)
    space=space_of(image)
    if model(space)!=1: space=device_rgb()
    pixels=(C.c_ubyte*(w*h*4))()
    ctx=context(pixels,w,h,8,w*4,space,5)
    draw(ctx,Rect(Point(0,0),Size(w,h)),image)
    release(ctx)
    return w,h,bytes(pixels)
rows=[]
for row in json.load(open(sys.argv[1]))['cases']:
    data=base64.b64decode(row['base64'])
    for factor in (2,4,8):
        got=decode(data,factor)
        if got is None: continue
        w,h,pixels=got
        rows.append({'name':row['name'],'factor':factor,'width':w,'height':h,'sha256':hashlib.sha256(pixels).hexdigest(),'rgba':base64.b64encode(pixels).decode()})
json.dump({'decoder':'macOS ImageIO, kCGImageSourceSubsampleFactor, alpha byte ignored (255 expected)','cases':rows},open(sys.argv[2],'w'),separators=(',',':'))
print(len(rows),'rows'); [print(r['name'],r['factor'],r['width'],r['height']) for r in rows[:12]]
