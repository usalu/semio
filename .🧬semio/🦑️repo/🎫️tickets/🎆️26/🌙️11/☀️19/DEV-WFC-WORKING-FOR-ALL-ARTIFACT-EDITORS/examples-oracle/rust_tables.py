"""Reads the constant tables of an example's Rust source as Python values (standard library only)."""

import ast
import re


def source(path):
    return open(path, encoding="utf-8").read()


def literal(text):
    strings = []

    def stash(match):
        strings.append(match.group(0))
        return f"\x00{len(strings) - 1}\x00"

    text = re.sub(r'"(?:\\.|[^"\\])*"', stash, text)
    text = text.replace("&[", "[")
    text = re.sub(r"Mark::(\w+)\(", r'("\1", ', text)
    text = re.sub(r"(?:Tile|Base) \{ (.*?) \}", r"{\1}", text)
    text = re.sub(r"(\{|, )(id|label|weight|base|turns|sockets|marks): ", r'\1"\2": ', text)
    text = re.sub(r"&?\b([A-Z][A-Z0-9_]*)\b", r'"\1"', text)
    text = re.sub(r"\x00(\d+)\x00", lambda m: strings[int(m.group(1))], text)
    return ast.literal_eval(text)


def constant(path, name):
    match = re.search(rf"^(?:pub )?const {name}: [^=]+= (.*?);$", source(path), re.M | re.S)
    return literal(match.group(1).strip())


def scalar(path, name):
    return int(re.search(rf"^(?:pub )?const {name}: \w+ = (-?\d+);", source(path), re.M).group(1))
