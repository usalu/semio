import ctypes
import sys

objc = ctypes.CDLL('/usr/lib/libobjc.A.dylib')
ctypes.CDLL('/System/Library/Frameworks/Foundation.framework/Foundation')
ctypes.CDLL('/System/Library/Frameworks/PDFKit.framework/PDFKit')
objc.objc_getClass.argtypes = [ctypes.c_char_p]
objc.objc_getClass.restype = ctypes.c_void_p
objc.sel_registerName.argtypes = [ctypes.c_char_p]
objc.sel_registerName.restype = ctypes.c_void_p
send = objc.objc_msgSend
send.restype = ctypes.c_void_p

def call(receiver, selector, *args):
    send.argtypes = [ctypes.c_void_p, ctypes.c_void_p] + [ctypes.c_void_p] * len(args)
    return send(receiver, objc.sel_registerName(selector.encode()), *args)

pool = call(objc.objc_getClass(b'NSAutoreleasePool'), 'new')
path = call(objc.objc_getClass(b'NSString'), 'stringWithUTF8String:', ctypes.c_char_p(sys.argv[1].encode()))
url = call(objc.objc_getClass(b'NSURL'), 'fileURLWithPath:', path)
doc = call(call(objc.objc_getClass(b'PDFDocument'), 'alloc'), 'initWithURL:', url)
string = call(doc, 'string')
raw = call(string, 'UTF8String')
text = ctypes.string_at(raw).decode('utf-8')
term = sys.argv[2]
pos = text.upper().find(term.upper())
print(text[max(0, pos - 500):pos + 4000] if pos >= 0 else 'not found')
call(pool, 'drain')
