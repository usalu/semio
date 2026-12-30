import json
import struct
from pathlib import Path


def pad(data, multiple):
    return data + bytes(-len(data) % multiple)


def sized(data, alignment):
    data = pad(data, alignment)
    return struct.pack(">I", len(data)) + data


def document(case):
    width, height, name = case["width"], case["height"], case["name"]
    rgba = bytes(case["rgba"])
    assert len(rgba) == width * height * 4
    planes = [rgba[channel::4] for channel in range(4)]
    legacy = name.encode("ascii")
    unicode = pad(struct.pack(">I", len(name)) + name.encode("utf-16-be"), 4)
    extra = struct.pack(">II", 0, 0) + pad(bytes([len(legacy)]) + legacy, 4)
    extra += b"8BIMluni" + struct.pack(">I", len(unicode)) + unicode
    table = b"".join(struct.pack(">hI", channel, len(plane) + 2) for channel, plane in zip((0, 1, 2, -1), planes))
    record = struct.pack(">iiiiH", 0, 0, height, width, 4) + table
    record += b"8BIMnorm" + bytes([255, 0, 0, 0]) + sized(extra, 2)
    info = pad(struct.pack(">h", -1) + record + b"".join(b"\0\0" + plane for plane in planes), 4)
    layer_mask = sized(info, 4) + struct.pack(">I", 0)
    header = b"8BPS" + struct.pack(">H6xHIIHH", 1, 4, height, width, 8, 3)
    prefix = header + struct.pack(">II", 0, 0) + sized(layer_mask, 2)
    return prefix + b"\0\0" + b"".join(planes), len(info), len(layer_mask), len(prefix)


class Reference:
    def __init__(self, data, quota):
        if quota < len(data):
            raise ValueError("quotaTooSmall")
        self.data = data
        self.offset = 0
        self.pending = None
        self.cancelled = False
        self.sealed = False

    def offer(self, identity, offset, budget):
        if identity != ("operation", 7, "source"):
            raise ValueError("identity")
        if self.cancelled or self.sealed or self.pending is not None or offset != self.offset:
            raise ValueError("state")
        if budget == 0:
            return b""
        self.pending = self.data[offset:offset + budget]
        return self.pending

    def settle(self):
        if self.cancelled or self.pending is None:
            raise ValueError("state")
        result = self.pending
        self.offset += len(result)
        self.pending = None
        return result

    def seal(self):
        if self.cancelled or self.pending is not None or self.offset != len(self.data):
            raise ValueError("state")
        self.sealed = True


def refuses(call):
    try:
        call()
    except ValueError:
        return
    raise AssertionError("the invalid transition was accepted")


def main():
    fixture = json.loads(Path(__file__).with_name("psd-raw-document-transition.json").read_text())
    data, info, layer_mask, composite = document(fixture["input"])
    expected = fixture["expected"]
    assert (info, layer_mask, composite, len(data), data.hex()) == (expected["layerInfoBytes"], expected["layerMaskBytes"], expected["compositeOffset"], expected["fileBytes"], expected["hex"])
    refuses(lambda: Reference(data, len(data) - 1))
    for budget in fixture["budgets"]:
        owner = Reference(data, len(data))
        assert owner.offer(("operation", 7, "source"), 0, 0) == b""
        refuses(owner.seal)
        for identity in [("other", 7, "source"), ("operation", 8, "source"), ("operation", 7, "other")]:
            refuses(lambda: owner.offer(identity, 0, budget))
        emitted = bytearray()
        while owner.offset < len(data):
            piece = owner.offer(("operation", 7, "source"), owner.offset, budget)
            assert 0 < len(piece) <= budget
            refuses(lambda: owner.offer(("operation", 7, "source"), owner.offset, budget))
            emitted += owner.settle()
            refuses(lambda: owner.offer(("operation", 7, "source"), owner.offset - len(piece), budget))
        owner.seal()
        assert bytes(emitted) == data
        cancelled = Reference(data, len(data))
        cancelled.offer(("operation", 7, "source"), 0, budget)
        cancelled.cancelled = True
        refuses(cancelled.settle)
        refuses(cancelled.seal)
    print("independent struct framing and reference transitions passed")


if __name__ == "__main__":
    main()
