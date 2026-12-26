#!/usr/bin/env python3
"""📛️ Names of core function indices of a component, from the `name` section of its largest core module:
python3 names.py <component.wasm> <index>…"""
import sys


def leb(data, at):
    value = shift = 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 127) << shift
        shift += 7
        if byte < 128:
            return value, at


def sections(data, start, end):
    at = start
    while at < end:
        kind = data[at]
        size, body = leb(data, at + 1)
        yield kind, body, body + size
        at = body + size


def modules(data, start=0, end=None):
    end = len(data) if end is None else end
    component = data[start + 6] == 1
    if not component:
        yield start, end
        return
    for kind, low, high in sections(data, start + 8, end):
        if kind == 1:
            yield low, high
        elif kind == 4:
            yield from modules(data, low, high)


data = open(sys.argv[1], 'rb').read()
low, high = max(modules(data), key=lambda span: span[1] - span[0])
names = {}
for kind, body, stop in sections(data, low + 8, high):
    if kind != 0:
        continue
    length, at = leb(data, body)
    if data[at:at + length] != b'name':
        continue
    for sub, begin, _ in sections(data, at + length, stop):
        if sub == 1:
            count, cursor = leb(data, begin)
            for _ in range(count):
                index, cursor = leb(data, cursor)
                size, cursor = leb(data, cursor)
                names[index] = data[cursor:cursor + size].decode('utf-8', 'replace')
                cursor += size
print(f'{len(names)} named functions in a core module of {high - low} bytes')
for index in map(int, sys.argv[2:]):
    print(index, names.get(index, '?'))
