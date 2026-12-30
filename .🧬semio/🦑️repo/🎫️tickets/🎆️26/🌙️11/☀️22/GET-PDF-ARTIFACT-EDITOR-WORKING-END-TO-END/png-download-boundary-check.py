from io import BytesIO
from pathlib import Path
import struct
import random
import json
import zipfile
import zlib

PAGE = 4096
LIMIT = 134_217_728

class Sink:
    def __init__(self, maximum):
        assert 0 < maximum <= LIMIT
        self.maximum, self.pages, self.total, self.sealed = maximum, [], 0, False

    def offer(self, donor, funded=True):
        if not funded:
            return False
        assert not self.sealed and donor and 0 < len(donor[0]) <= PAGE
        assert self.total + len(donor[0]) <= self.maximum
        self.total += len(donor[0])
        self.pages.append(donor.pop())
        return True

    def seal(self):
        assert not self.sealed
        self.sealed = True

    def packet(self):
        assert self.sealed
        return self.pages

class PagedBytes:
    def __init__(self, maximum):
        self.sink, self.pending = Sink(maximum), bytearray()

    def write(self, data):
        while data:
            count = min(PAGE - len(self.pending), len(data))
            self.pending.extend(data[:count])
            data = data[count:]
            if len(self.pending) == PAGE:
                self.flush()

    def flush(self):
        if self.pending:
            donor = [self.pending]
            assert self.sink.offer(donor)
            self.pending = bytearray()

    def finish(self):
        self.flush()
        self.sink.seal()
        return self.sink.packet()

class StoredZip:
    def __init__(self, maximum):
        self.out, self.entries, self.offset = PagedBytes(maximum), [], 0

    def emit(self, data):
        self.out.write(data)
        self.offset += len(data)

    def add(self, name, pages):
        name = name.encode('utf-8')
        assert 0 < len(name) <= 65535
        start, crc, size = self.offset, 0, 0
        self.emit(struct.pack('<IHHHHHIIIHH', 0x04034b50, 20, 0x808, 0, 0, 0, 0, 0, 0, len(name), 0) + name)
        for page in pages:
            crc, size = zlib.crc32(page, crc), size + len(page)
            self.emit(page)
        assert size <= 0xffffffff and start <= 0xffffffff
        self.emit(struct.pack('<IIII', 0x08074b50, crc, size, size))
        self.entries.append((name, crc, size, start))

    def finish(self):
        start = self.offset
        for name, crc, size, offset in self.entries:
            self.emit(struct.pack('<IHHHHHHIIIHHHHHII', 0x02014b50, 20, 20, 0x808, 0, 0, 0, crc, size, size, len(name), 0, 0, 0, 0, 0, offset) + name)
        length, count = self.offset - start, len(self.entries)
        assert count <= 65535 and length <= 0xffffffff and start <= 0xffffffff
        self.emit(struct.pack('<IHHHHIIH', 0x06054b50, 0, 0, count, count, length, start, 0))
        return self.out.finish()

def chunk(kind, payload):
    return struct.pack('>I', len(payload)) + kind + payload + struct.pack('>I', zlib.crc32(kind + payload))

def png(width, height):
    rgba = random.Random(width * height).randbytes(width * height * 4)
    raw = b''.join(b'\0' + rgba[i:i + width * 4] for i in range(0, len(rgba), width * 4))
    return b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', width, height, 8, 6, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b'')

def main():
    law = json.loads((Path(__file__).parent / 'png-download-boundaries.json').read_text())
    assert (law['chunkBytes'], law['maximumTotalBytes']) == (PAGE, LIMIT)
    for case in law['pageCases']:
        donor = [bytearray(case['size'])]
        try:
            accepted = Sink(LIMIT).offer(donor)
        except AssertionError:
            accepted = False
        assert accepted == case['accepted']
    original = bytearray(b'x' * PAGE)
    donor = [original]
    sink = Sink(PAGE)
    assert not sink.offer(donor, False) and donor == [original] and sink.total == 0
    assert sink.offer(donor) and not donor and sink.pages[0] is original
    try:
        sink.packet()
        raise AssertionError('unsealed output escaped')
    except AssertionError as error:
        assert str(error) != 'unsealed output escaped'
    try:
        sink.offer([bytearray(b'x')])
        raise AssertionError('over-cap output escaped')
    except AssertionError as error:
        assert str(error) != 'over-cap output escaped'
    sink.seal()
    assert sink.packet()[0] is original
    images = [('page-1.png', png(64, 32)), ('seite-ü-2.png', png(73, 33))]
    archive = StoredZip(LIMIT)
    for name, data in images:
        archive.add(name, [data[i:i + PAGE] for i in range(0, len(data), PAGE)])
    pages = archive.finish()
    assert len(pages) > 1 and all(0 < len(page) <= PAGE for page in pages)
    with zipfile.ZipFile(BytesIO(b''.join(pages))) as reference:
        assert reference.namelist() == [name for name, _ in images]
        assert reference.testzip() is None
        for name, data in images:
            assert reference.read(name) == data
            assert data.startswith(b'\x89PNG\r\n\x1a\n')
            assert zlib.decompress(data[41:-16])
    print('single-page ownership, funded refusal, exact cap, seal and multi-page ZIP verified with Python zipfile and zlib')

if __name__ == '__main__':
    main()
