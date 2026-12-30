import json
from pathlib import Path
import base64

ROOT = Path(__file__).parent

def cases():
    limits = [
        ('small', 2048, [16, 8, 24], False),
        ('image', 256 * 1024, [512 * 1024, 0, 0], True),
        ('attachment', 256 * 1024, [0, 512 * 1024, 0], True),
        ('retained-stream', 256 * 1024, [0, 0, 512 * 1024], True),
        ('combined', 256 * 1024, [46 * 1024, 46 * 1024, 46 * 1024], True),
        ('base64-exact', 18, [7, 0, 0], False),
        ('base64-one-short', 11, [7, 0, 0], True),
    ]
    for name, limit, sizes, _ in limits:
        source = json.dumps([base64.b64encode(bytes(n)).decode('ascii') for n in sizes if n], separators=(',', ':'))
        yield name, limit, sizes, len(source.encode('utf-8'))

if __name__ == '__main__':
    print(json.dumps(list(cases())))
