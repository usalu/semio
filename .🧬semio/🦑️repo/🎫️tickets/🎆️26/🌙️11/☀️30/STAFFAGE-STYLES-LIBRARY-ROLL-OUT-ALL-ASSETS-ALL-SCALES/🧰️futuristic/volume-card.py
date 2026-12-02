"""🧊 Draw opposed axonometric views of a styled volume at a scale with no drawing."""
import json,math,struct,sys,zlib
from pathlib import Path
path=Path(sys.argv[1])
triangles=json.loads(path.read_text())
width,height=576,290
pixels=bytearray(b'\xff'*(width*height*3))

def fill(points,colour):
    """🔺 Rasterise one triangle into the RGB strip."""
    for y in range(max(0,math.ceil(min(p[1] for p in points))),min(height,math.ceil(max(p[1] for p in points)))):
        row=y+.5
        cuts=[]
        for (x0,y0),(x1,y1) in zip(points,points[1:]+points[:1]):
            if min(y0,y1)<=row<max(y0,y1):cuts.append(x0+(row-y0)*(x1-x0)/(y1-y0))
        if len(cuts)!=2:continue
        left=max(0,math.ceil(min(cuts)-.5))
        right=min(width,math.ceil(max(cuts)-.5))
        if right>left:pixels[(y*width+left)*3:(y*width+right)*3]=colour*(right-left)

def chunk(kind,data):
    """📦 Encode a PNG chunk with its length and checksum."""
    return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data))

for side in (1,-1):
    projected=[]
    for colour,tri in triangles:
        pts=[(side*(x-.65*z),-y+side*(.21*x+.32*z)) for x,y,z in tri]
        projected.append((sum(side*(.65*x+z) for x,y,z in tri),colour,pts))
    points=[p for _,_,pts in projected for p in pts]
    x0,y0=map(min,zip(*points))
    x1,y1=map(max,zip(*points))
    zoom=min(250/(x1-x0),240/(y1-y0))
    offset=144 if side==1 else 432
    for _,colour,pts in sorted(projected):
        colour=colour.lstrip('#')
        if len(colour)==3:colour=''.join(c*2 for c in colour)
        fill([(offset+(x-(x1+x0)/2)*zoom,25+(y-y0)*zoom) for x,y in pts],bytes.fromhex(colour[:6]))
target=path.with_suffix('.png')
raw=b''.join(b'\0'+pixels[y*width*3:(y+1)*width*3] for y in range(height))
target.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',width,height,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(raw))+chunk(b'IEND',b''))
path.unlink()
print('written',target)
