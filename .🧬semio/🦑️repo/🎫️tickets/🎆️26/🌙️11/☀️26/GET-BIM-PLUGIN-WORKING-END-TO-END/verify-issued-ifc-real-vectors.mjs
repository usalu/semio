import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const cases = JSON.parse(readFileSync(new URL("./issued-ifc-real.vectors.json", import.meta.url), "utf8"));
const python = Bun.spawnSync(["python3", "-c", `
import json
import math
import struct
import sys

for text in json.load(sys.stdin):
    number = float(text)
    print(struct.pack(">d", number).hex() if math.isfinite(number) else "refused")
`], { stdin: Buffer.from(JSON.stringify(cases.map(row => row.original))) });
assert.equal(python.exitCode, 0, python.stderr.toString());
const independent = python.stdout.toString().trimEnd().split("\n");
for (const [index, row] of cases.entries()) {
    const [, sign, integer, fraction, rawExponent] = /^([+-]?)([0-9]+)\.([0-9]*)(?:[eE]([+-]?[0-9]+))?$/.exec(row.original);
    const coefficient = integer + fraction;
    assert.ok(coefficient.length <= 384);
    const normal = (sign === "-" ? "-" : "") + coefficient + "e" + (Number(rawExponent ?? 0) - fraction.length);
    const value = Number(normal);
    const result = Number.isFinite(value) ? Buffer.alloc(8) : undefined;
    result?.writeDoubleBE(value);
    const actual = result?.toString("hex") ?? "refused";
    assert.equal(actual, row.bits, row.original);
    assert.equal(actual, independent[index], row.original);
}
console.log(cases.length + " normalized IFC real bit vectors agree with Python");
