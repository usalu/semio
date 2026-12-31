import struct
import zlib
from pathlib import Path

fixtures=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧪️tests/🧫️fixtures')
expected=(fixtures/'editable-raw-layers.txt').read_text().splitlines()
for filename,wide in [('rgb8-rle-layers-synthetic.psd',False),('rgb8-rle-layers-synthetic.psb',True),('rgb8-mixed-layers-synthetic.psd',False),('rgb8-mixed-layers-synthetic.psb',True),('rgb8-zip-layers-synthetic.psd',False),('rgb8-zip-layers-synthetic.psb',True),('rgb8-predicted-layers-synthetic.psd',False),('rgb8-predicted-layers-synthetic.psb',True)]:
    data=(fixtures/filename).read_bytes();at=26
    for _ in range(2): length,=struct.unpack_from('>I',data,at);at+=4+length
    fmt='>Q' if wide else '>I';width=8 if wide else 4
    section,=struct.unpack_from(fmt,data,at);at+=width
    info,=struct.unpack_from(fmt,data,at);at+=width;end=at+info
    count,=struct.unpack_from('>h',data,at);at+=2;records=[]
    for _ in range(abs(count)):
        rect=struct.unpack_from('>iiii',data,at);at+=16;n,=struct.unpack_from('>H',data,at);at+=2;channels=[]
        for _ in range(n):
            ident,=struct.unpack_from('>h',data,at);length,=struct.unpack_from(fmt,data,at+2);at+=2+width;channels.append((ident,length))
        at+=12;size,=struct.unpack_from('>I',data,at);at+=4;extra=data[at:at+size];at+=size;masklen,=struct.unpack_from('>I',extra,0);mask=struct.unpack_from('>iiii',extra,4) if masklen else None;records.append((rect,mask,channels))
    for index,(rect,mask,channels) in enumerate(records):
        planes={}
        for ident,length in channels:
            chunk=data[at:at+length];at+=length
            top,left,bottom,right=mask if ident==-2 else rect;w,h=right-left,bottom-top
            code,=struct.unpack_from('>H',chunk,0)
            if code==0:
                out=chunk[2:];assert len(out)==w*h
            elif code in (2,3):
                decoder=zlib.decompressobj();out=bytearray(decoder.decompress(chunk[2:])+decoder.flush());assert decoder.eof and not decoder.unused_data and not decoder.unconsumed_tail and len(out)==w*h
                if code==3:
                    for row in range(h):
                        start=row*w
                        for i in range(1,w): out[start+i]=(out[start+i]+out[start+i-1]) & 255
            else:
                assert code==1
                counts=struct.unpack_from('>'+('I' if wide else 'H')*h,chunk,2);pos=2+(4 if wide else 2)*h;out=bytearray()
                for size in counts:
                    row=chunk[pos:pos+size];pos+=size;decoded=bytearray();r=0
                    while r<len(row):
                        control=struct.unpack_from('>b',row,r)[0];r+=1
                        if control>=0: n=control+1;decoded.extend(row[r:r+n]);r+=n
                        elif control!=-128: n=1-control;decoded.extend(row[r:r+1]*n);r+=1
                    assert len(decoded)==w;out.extend(decoded)
                assert pos==len(chunk)
            planes[ident]=bytes(out)
        n=(rect[2]-rect[0])*(rect[3]-rect[1]);rgba=bytes(v for i in range(n) for v in (planes[0][i],planes[1][i],planes[2][i],planes.get(-1,bytes([255])*n)[i]));fields=expected[index].split('|');assert rgba.hex()==fields[6];assert planes.get(-2,b'').hex()==fields[8]
    assert at in (end,end-1) and not any(data[at:end]);print(filename,abs(count),'layer outputs matched')

for line in (fixtures/'layer-packbits-stream.txt').read_text().splitlines():
    name,w,h,encoded,expected=line.split('|');w=int(w);h=int(h);chunk=bytes.fromhex(encoded);assert chunk[:2]==b'\0\1'
    counts=struct.unpack_from('>'+'H'*h,chunk,2);pos=2+2*h;out=bytearray()
    for size in counts:
        row=chunk[pos:pos+size];pos+=size;decoded=bytearray();at=0
        while at<len(row):
            control=struct.unpack_from('>b',row,at)[0];at+=1
            if control>=0: n=control+1;decoded.extend(row[at:at+n]);at+=n
            elif control!=-128: n=1-control;decoded.extend(row[at:at+1]*n);at+=1
        assert len(decoded)==w;out.extend(decoded)
    assert pos==len(chunk) and out.hex()==expected
    print(name,'streaming row vector matched')

import csv
with (fixtures/'layer-rle-page-boundary.csv').open(newline='') as stream:
    cases=list(csv.DictReader(stream))
for case in cases:
    w=int(case['width']);height=int(case['height']);page=int(case['page_pixels']);expected_pages=int(case['pages'])
    assert height==1
    for key in ('red','green','blue'):
        value=int(case[key]);packed=bytes([129,value])*(w//128)+(bytes([w%128-1])+bytes([value])*(w%128) if w%128 else b'');decoded=bytearray();at=0
        while at<len(packed):
            control=struct.unpack_from('>b',packed,at)[0];at+=1
            if control>=0: count=control+1;decoded.extend(packed[at:at+count]);at+=count
            elif control!=-128: count=1-control;decoded.extend(packed[at:at+1]*count);at+=1
        assert decoded==bytes([value])*w
        assert len([decoded[i:i+page] for i in range(0,len(decoded),page)])==expected_pages
    print(w,'PackBits samples matched across',expected_pages,'pages')
