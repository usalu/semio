"""🔎️ Marks exact paging-refusal instructions in a temporary arm64 test executable."""

from collections import defaultdict
from hashlib import sha256
import struct
import sys


def patch_traps(binary, addresses):
    header = binary.read(32)
    magic, cpu, _, _, count, length, _, _ = struct.unpack('<8I', header)
    if (magic, cpu) != (0xfeedfacf, 0x100000c):
        raise ValueError('The fixture requires a thin arm64 Mach-O executable')
    commands = binary.read(length)
    offset = 0
    text = signature = None
    for _ in range(count):
        kind, size = struct.unpack_from('<2I', commands, offset)
        if kind == 0x19 and commands[offset + 8:offset + 24].rstrip(b'\0') == b'__TEXT':
            text = struct.unpack_from('<4Q', commands, offset + 24)
        if kind == 0x1d:
            signature = struct.unpack_from('<2I', commands, offset + 8)
        offset += size
    if text is None or signature is None:
        raise ValueError('The executable needs text and an embedded signature')
    address, _, start, size_text = text
    signature_start, signature_size = signature
    binary.seek(signature_start)
    magic, size, count, entry, relative = struct.unpack('>5I', binary.read(20))
    if magic != 0xfade0cc0 or size > signature_size or count != 1 or entry != 0:
        raise ValueError('Expected exactly one embedded code directory')
    directory = signature_start + relative
    binary.seek(directory)
    magic, size, version, flags, hashes, _, special, slots, limit, hash_size, hash_type, _, shift = struct.unpack('>9I4B', binary.read(40))
    if (magic, hash_type, hash_size, special) != (0xfade0c02, 2, 32, 0) or not flags & 2 or limit != signature_start:
        raise ValueError('Expected the executable’s ad-hoc SHA-256 code directory')
    if not 12 <= shift <= 16 or hashes + slots * hash_size > size or directory + size > signature_start + signature_size:
        raise ValueError('Invalid code directory page-hash bounds')
    if version >= 0x20100:
        binary.seek(directory + 44)
        if binary.read(4) != b'\0' * 4:
            raise ValueError('Scattered signature pages are unsupported')
    page_size = 1 << shift
    traps = defaultdict(list)
    for pc in addresses:
        if pc % 4 or not address <= pc <= address + size_text - 4:
            raise ValueError(f'Paging instruction outside the text mapping at {pc:#x}')
        instruction = start + pc - address
        page, within = divmod(instruction, page_size)
        if page >= slots:
            raise ValueError(f'Paging instruction outside the signed slots at {pc:#x}')
        traps[page].append(within)
    for page, positions in sorted(traps.items()):
        page_start = page * page_size
        hash_start = directory + hashes + page * hash_size
        binary.seek(page_start)
        block = bytearray(binary.read(min(page_size, limit - page_start)))
        binary.seek(hash_start)
        if binary.read(hash_size) != sha256(block).digest():
            raise ValueError(f'Existing ad-hoc hash does not match page {page}')
        for within in positions:
            opcode, = struct.unpack_from('<I', block, within)
            if opcode & 0xffc00000 != 0x91000000:
                raise ValueError(f'Expected the paging refusal ADD at file offset {page_start + within:#x}')
            struct.pack_into('<I', block, within, 0xd421e000)
        binary.seek(page_start)
        binary.write(block)
        binary.seek(hash_start)
        binary.write(sha256(block).digest())


with open(sys.argv[2]) as address_file:
    sites = {int(line.split(maxsplit=1)[0], 16) for line in address_file if line.strip()}
if not sites:
    raise SystemExit('No paging-refusal sites found')
with open(sys.argv[1], 'r+b') as image:
    patch_traps(image, sites)
print(f'Patched {len(sites)} exact paging-refusal instructions')
