import json, struct, sys
data = open(sys.argv[1], "rb").read()

def crc32c(bytes_):
    crc = 0xFFFFFFFF
    for byte in bytes_:
        crc ^= byte
        for _ in range(8):
            crc = (crc >> 1) ^ (0x82F63B78 if crc & 1 else 0)
    return crc ^ 0xFFFFFFFF

assert crc32c(b"123456789") == 0xE3069283
frames = []
for at in range(len(data) - 3):
    if data[at] != 1 or data[at + 1] != 0x47:
        continue
    end, length, shift = at + 2, 0, 0
    while True:
        byte = data[end]
        end += 1
        length |= (byte & 0x7F) << shift
        shift += 7
        if not byte & 0x80:
            break
    if data[end : end + 1] != b"{" or end + length > len(data):
        continue
    frames.append((at, data[at : end + length], json.loads(data[end : end + length])))
print(len(frames), "operations, every declared length parses as one JSON document")
at, frame, value = frames[0]
print("first operation:", value["mutation"], "bytes", len(frame))
print("Pack header check over the same bytes: stored", hex(struct.unpack("<I", frame[20:24])[0]), "computed", hex(crc32c(frame[:20])))
