"""🔬️ Resolves recorded Mach-O file addresses against the original executable."""

import bisect
import mmap
import re
import struct
import sys


def symbolize(binary, frames):
    offset = 32
    for _ in range(struct.unpack_from('<I', binary, 16)[0]):
        command, size = struct.unpack_from('<II', binary, offset)
        if command == 2:
            symbols, count, strings, string_size = struct.unpack_from('<IIII', binary, offset + 8)
        if command == 0x19 and binary[offset + 8:offset + 24].rstrip(b'\0') == b'__TEXT':
            text_address, text_size = struct.unpack_from('<QQ', binary, offset + 24)
        offset += size
    targets = sorted({address for address in frames if text_address <= address < text_address + text_size})
    closest = {address: (0, 0) for address in targets}
    for name_offset, kind, section, _, address in struct.iter_unpack('<IBBHQ', memoryview(binary)[symbols:symbols + count * 16]):
        if not name_offset or section != 1 or kind & 0x0e != 0x0e or kind & 0xe0:
            continue
        index = bisect.bisect_left(targets, address)
        while index < len(targets):
            target = targets[index]
            if address > closest[target][0]:
                closest[target] = (address, name_offset)
            index += 1
    for target in frames:
        address, name_offset = closest.get(target, (0, 0))
        if not name_offset:
            print(f'{target:#x} ?')
            continue
        start = strings + name_offset
        name = binary[start:binary.find(b'\0', start, strings + string_size)].decode(errors='replace')
        print(f'{target:#x} {name} + {target - address:#x}')


with open(sys.argv[2]) as log:
    frames = [int(value, 16) for value in re.findall(r'\bCAD-HISTORY-FILE-PC (0x[0-9a-f]+)$', log.read(), re.MULTILINE)]
if not frames:
    raise SystemExit('No paging-refusal stack was captured')
if len(sys.argv) > 3:
    with open(sys.argv[3]) as expected:
        sites = {int(line.split(maxsplit=1)[0], 16) for line in expected if line.strip()}
    if frames[0] not in sites:
        raise SystemExit(f'Unexpected interrupted instruction {frames[0]:#x}')
with open(sys.argv[1], 'rb') as binary, mmap.mmap(binary.fileno(), 0, access=mmap.ACCESS_READ) as mapped:
    symbolize(mapped, frames)
