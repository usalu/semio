"""📚 Verify a signed, bounded cursor-to-head window on caller-owned descriptors."""
import hashlib
import os
import re

MAX_SEGMENT = 8*1024*1024
MAX_TOTAL = 64*1024*1024
MAX_EARLIER = 128
MAX_LINE = 65536
SHA = re.compile(r'[a-f0-9]{64}\Z')

def integer(value, low, high):
    """🔢 Refuse booleans and values outside the bounded integer domain."""
    if type(value) is not int or not low <= value <= high: raise ValueError('integer range')

def digest(value):
    """🔐 Require a canonical literal digest."""
    if type(value) is not str or SHA.fullmatch(value) is None: raise ValueError('digest')

def verify(start, head, segments, open_segment, tick):
    """🚧 Check signed extents; caller owns descriptors, authentication and final identity checks."""
    if type(start) is not dict or set(start) != {'segment','bytes'} or type(head) is not dict or type(segments) is not list: raise ValueError('shape')
    integer(start['segment'],0,999999999999); integer(start['bytes'],0,MAX_SEGMENT)
    integer(head['segment'],0,999999999999); integer(head['bytes'],1,MAX_SEGMENT); integer(head['events'],1,MAX_SEGMENT); digest(head['segmentSha256'])
    distance = head['segment']-start['segment']
    if not 0 <= distance <= MAX_EARLIER or len(segments) != distance: raise ValueError('window range')
    total = head['bytes']
    for index,row in enumerate(segments):
        if type(row) is not dict or set(row) != {'segment','bytes','sha256'}: raise ValueError('segment shape')
        integer(row['segment'],0,999999999999); integer(row['bytes'],1,MAX_SEGMENT); digest(row['sha256'])
        if row['segment'] != start['segment']+index: raise ValueError('segment gap or order')
        total += row['bytes']
    if total > MAX_TOTAL: raise ValueError('aggregate segment limit')
    rows = [(row['segment'],row['bytes'],row['sha256']) for row in segments]+[(head['segment'],head['bytes'],head['segmentSha256'])]
    for number,size,expected in rows:
        tick(); fd,actual_size = open_segment(number)
        integer(fd,0,2**31-1); integer(actual_size,0,MAX_SEGMENT)
        if actual_size != size: raise ValueError('extent mismatch')
        offset = start['bytes'] if number == start['segment'] else 0
        if offset > size: raise ValueError('cursor past extent')
        os.lseek(fd,0,os.SEEK_SET)
        remaining = size; position = 0; lines = 0; line_size = 0; boundary = offset == 0; end_byte = b''; hasher = hashlib.sha256()
        while remaining:
            tick(); block = os.read(fd,min(65536,remaining))
            if not block: raise ValueError('short read')
            if position < offset <= position+len(block): boundary = block[offset-position-1] == 10
            position += len(block); remaining -= len(block); hasher.update(block); lines += block.count(b'\n'); end_byte = block[-1:]
            parts = block.split(b'\n')
            for part in parts[:-1]:
                line_size += len(part)+1
                if line_size > MAX_LINE: raise ValueError('line limit')
                line_size = 0
            line_size += len(parts[-1])
            if line_size > MAX_LINE: raise ValueError('line limit')
        if not boundary or end_byte != b'\n': raise ValueError('cursor or end misaligned')
        if hasher.hexdigest() != expected: raise ValueError('segment digest')
        if number == head['segment'] and lines != head['events']: raise ValueError('terminal event count')
    tick()
    return True
