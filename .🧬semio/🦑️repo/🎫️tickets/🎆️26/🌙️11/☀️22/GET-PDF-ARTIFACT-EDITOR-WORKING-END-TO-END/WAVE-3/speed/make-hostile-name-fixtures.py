import sys
def build(objects):
    out=bytearray(b"%PDF-1.7\n"); offsets=[]
    for number,body in enumerate(objects,1):
        offsets.append(len(out)); out+=b"%d 0 obj\n"%number+body+b"\nendobj\n"
    start=len(out); out+=b"xref\n0 %d\n0000000000 65535 f \n"%(len(objects)+1)
    for offset in offsets: out+=b"%010d 00000 n \n"%offset
    out+=b"trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n"%(len(objects)+1,start)
    return bytes(out)
def stream(entries,data): return b"<< "+entries+b" /Length %d >>\nstream\n"%len(data)+data+b"\nendstream"
def image(data,extra=b""): return stream(b"/Type /XObject /Subtype /Image /Width 2 /Height 2 /ColorSpace /DeviceGray /BitsPerComponent 8"+extra,data)
def document(resources,content,objects):
    return build([b"<< /Type /Catalog /Pages 2 0 R >>",b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 100 100] /Resources << /XObject << "+resources+b" >> >> /Contents 4 0 R >>",stream(b"",content)]+objects)
root=sys.argv[1]
open(root+"/non-utf8-name.pdf","wb").write(document(b"/#FF 5 0 R",b"q 50 0 0 50 10 10 cm /#FF Do Q",[image(b"0Uau",b" /SMask 6 0 R"),image(b"uaU0")]))
long=b"L"*200
form=stream(b"/Type /XObject /Subtype /Form /BBox [0 0 10 10] /Resources << /XObject << /"+long+b" 7 0 R >> >>",b"/"+long+b" Do")
open(root+"/long-mask-name.pdf","wb").write(document(b"/Fm 5 0 R /Im 6 0 R",b"q /Fm Do Q q 50 0 0 50 10 10 cm /Im Do Q",[form,image(b"0Uau",b" /SMask 7 0 R"),image(b"uaU0")]))
