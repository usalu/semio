import pathlib
import sys


def integer(stream):
    value = 0
    for shift in range(0, 35, 7):
        raw = stream.read(1)
        if not raw:
            raise EOFError("truncated unsigned LEB128")
        byte = raw[0]
        value |= (byte & 127) << shift
        if byte < 128:
            return value
    raise ValueError("invalid u32 LEB128")


def symbols(path, indices):
    with path.open("rb") as stream:
        if stream.read(8) != b"\0asm\x01\0\0\0":
            raise ValueError(f"{path} is not core WebAssembly")
        while section := stream.read(1):
            size = integer(stream)
            start = stream.tell()
            end = start + size
            if end > path.stat().st_size:
                raise ValueError(f"truncated section at {start}")
            if section == b"\0":
                name = stream.read(integer(stream)).decode()
                print(f"{path.name}: custom {name}, {size} bytes")
                if name == "name":
                    while stream.tell() < end:
                        subsection = stream.read(1)
                        subsection_size = integer(stream)
                        subsection_end = stream.tell() + subsection_size
                        if subsection == b"\x01":
                            for _ in range(integer(stream)):
                                index = integer(stream)
                                name_size = integer(stream)
                                if index in indices:
                                    print(f"  {index}: {stream.read(name_size).decode()}")
                                else:
                                    stream.seek(name_size, 1)
                        stream.seek(subsection_end)
            stream.seek(end)


if __name__ == "__main__":
    directory = pathlib.Path(sys.argv[1])
    indices = set(map(int, sys.argv[2:]))
    for core in sorted(directory.glob("*.wasm")):
        print(f"{core.name}: {core.stat().st_size} bytes")
        symbols(core, indices)
