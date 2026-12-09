"""🧯️ Names the kernel module that holds a bugcheck's faulting address, from a Windows kernel triage minidump (PAGEDU64).

Usage: python -I kernel-dump-module.py <dump> [<hex faulting address>]
Without an address it reads the bugcheck parameters from the dump header and tries each one that lies in a module, then lists the
modules whose code addresses sit on the stored stack after the faulting address (the callers, such as the mini-redirector that called rdbss.sys).
See https://learn.microsoft.com/windows-hardware/drivers/debugger/bug-check-0x50--page-fault-in-nonpaged-area
"""
import struct
import sys


def drivers(data):
    """📚️ Every (base, size, name) driver entry of the triage dump, found by its loader-entry shape: DllBase at +0x30 and SizeOfImage at +0x40 of a KLDR_DATA_TABLE_ENTRY64, preceded by the DUMP_STRING offset of its name."""
    found = {}
    for entry in range(8, len(data) - 0x50, 8):
        base, = struct.unpack_from("<Q", data, entry + 0x30)
        if base >> 44 != 0xFFFFF or base & 0xFFF:
            continue
        size, = struct.unpack_from("<I", data, entry + 0x40)
        if not 0x1000 <= size <= 0x10000000:
            continue
        name_at, = struct.unpack_from("<I", data, entry - 8)
        if not 0 < name_at < len(data) - 8:
            continue
        length, = struct.unpack_from("<I", data, name_at)
        if not 0 < length < 128:
            continue
        name = data[name_at + 4:name_at + 4 + 2 * length].decode("utf-16-le", "replace")
        if name.lower().endswith((".sys", ".dll", ".exe")):
            found[base] = (base, size, name)
    return sorted(found.values())


def bugcheck(data):
    """🧾️ The bugcheck code and its four parameters from the DUMP_HEADER64."""
    code, = struct.unpack_from("<I", data, 0x38)
    return code, struct.unpack_from("<4Q", data, 0x40)


def callers(data, table, address):
    """🪜️ The modules whose code addresses lie in the 8 KiB of stored stack after the first aligned copy of the faulting address, in stack order and once per run: the call chain of the faulting thread, read without symbols."""
    import bisect
    bases = [base for base, _, _ in table]
    needle = struct.pack("<Q", address)
    start = data.find(needle)
    while start != -1 and start % 8:
        start = data.find(needle, start + 1)
    if start == -1:
        return []
    chain = []
    for offset in range(start, min(len(data) - 8, start + 0x2000), 8):
        value, = struct.unpack_from("<Q", data, offset)
        index = bisect.bisect_right(bases, value) - 1
        if index >= 0:
            base, size, name = table[index]
            if base + 0x1000 <= value < base + size and (not chain or chain[-1][0] != name):
                chain.append((name, value - base))
    return chain


def main():
    """🔎️ Prints the dump's bugcheck and the module (with offset) holding the faulting address."""
    data = open(sys.argv[1], "rb").read()
    if data[:8] != b"PAGEDU64":
        sys.exit(f"{sys.argv[1]}: not a 64-bit kernel dump ({data[:8]!r})")
    code, params = bugcheck(data)
    table = drivers(data)
    print(f"bugcheck 0x{code:08X} ({', '.join(f'0x{p:016X}' for p in params)}); {len(table)} driver entries")
    targets = [int(sys.argv[2], 16)] if len(sys.argv) > 2 else list(params)
    for address in targets:
        hits = [(name, address - base) for base, size, name in table if base <= address < base + size]
        if hits:
            for name, offset in hits:
                print(f"0x{address:016X} -> {name}+0x{offset:X}")
        elif len(sys.argv) > 2:
            print(f"0x{address:016X} -> no driver entry covers it")
        if hits:
            chain = callers(data, table, address)
            print("stack modules: " + (" <- ".join(f"{name}+0x{offset:X}" for name, offset in chain[:24]) or "none stored"))


if __name__ == "__main__":
    main()
