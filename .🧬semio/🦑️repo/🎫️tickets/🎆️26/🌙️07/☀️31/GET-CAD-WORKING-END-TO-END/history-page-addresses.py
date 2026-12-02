"""🔎️ Locates arm64 instructions that form the address of the exact paging refusal."""

import bisect
import mmap
import struct
import sys


def addresses(data):
    assert struct.unpack_from('<I', data)[0] == 0xfeedfacf
    at = 32
    for _ in range(struct.unpack_from('<I', data, 16)[0]):
        kind, size = struct.unpack_from('<II', data, at)
        if kind == 2:
            symtab = struct.unpack_from('<IIII', data, at + 8)
        if kind == 0x19 and data[at + 8:at + 24].rstrip(b'\0') == b'__TEXT':
            vm, size_vm, offset, size_file = struct.unpack_from('<QQQQ', data, at + 24)
        at += size
    symbols, count, strings, string_size = symtab
    refusal = b'funded final payload extent cannot extend or reallocate'
    literal = set()
    offset_in_file = data.find(refusal, offset, offset + size_file)
    while offset_in_file >= 0:
        literal.add(vm + offset_in_file - offset)
        offset_in_file = data.find(refusal, offset_in_file + len(refusal), offset + size_file)
    assert literal, 'paging refusal literal is absent'
    sites, boundaries = [], set()
    for slot in range(count):
        start, kind, _, _, addr = struct.unpack_from('<IBBHQ', data, symbols + slot * 16)
        if not (kind & 0x0e) or not vm <= addr < vm + size_vm:
            continue
        boundaries.add(addr)
        if not start:
            continue
        start += strings
        name = data[start:data.find(b'\0', start, strings + string_size)]
        if b'next_page_allocation_bytes_for_limit' in name or b'select_reservation_inner' in name:
            sites.append((addr, name))
    boundaries = sorted(boundaries)
    for address, name in sites:
        limit = boundaries[bisect.bisect_right(boundaries, address)]
        pc = address
        candidates = {}
        while pc + 4 <= limit:
            instr = struct.unpack_from('<I', data, offset + pc - vm)[0]
            if instr & 0x9f000000 == 0x90000000:
                register = instr & 31
                displacement = ((instr >> 29) & 3) | (((instr >> 5) & 0x7ffff) << 2)
                if displacement & 0x100000:
                    displacement -= 0x200000
                candidates[register] = ((pc & ~0xfff) + (displacement << 12), pc)
            if instr & 0xffc00000 == 0x91000000:
                source = (instr >> 5) & 31
                candidate = candidates.get(source)
                if candidate and pc - candidate[1] <= 16 and candidate[0] + ((instr >> 10) & 0xfff) in literal:
                    yield pc, name.decode()
            pc += 4


with open(sys.argv[1], 'rb') as binary, mmap.mmap(binary.fileno(), 0, access=mmap.ACCESS_READ) as data:
    for address, symbol in sorted(set(addresses(data))):
        print(f'{address:#x} {symbol}')
