import {strict as assert} from "node:assert";
import {pathToFileURL} from "node:url";

const {beyondStorageV1: previous} = await import(pathToFileURL(process.argv[2]!).href);
const {beyondStorageV1: current} = await import(pathToFileURL(process.argv[3]!).href);
const size = 1024 * 1024;
const absent = new Uint8Array(size);
const dense = absent.slice().fill(0x65);
const last = absent.slice();
const marker = new TextEncoder().encode("edit-095baeb893b7bf53#65536");
last.set(marker, last.length - marker.length);

function sample(check: (input: Uint8Array) => boolean, input: Uint8Array, expected: boolean): number {
  const started = performance.now();
  const actual = check(input);
  const elapsed = performance.now() - started;
  assert.equal(actual, expected);
  return elapsed;
}

for (const [label, input, expected] of [["zero-filled", absent, false], ["dense prefix byte", dense, false], ["oversize marker at end", last, true]] as const) {
  for (let i = 0; i < 3; i++) {
    sample(previous, input, expected);
    sample(current, input, expected);
  }
  const oldTimes = [];
  const newTimes = [];
  for (let i = 0; i < 13; i++) {
    if (i % 2 === 0) {
      oldTimes.push(sample(previous, input, expected));
      newTimes.push(sample(current, input, expected));
    } else {
      newTimes.push(sample(current, input, expected));
      oldTimes.push(sample(previous, input, expected));
    }
  }
  const median = (series: number[]) => series.toSorted((a, b) => a - b)[Math.floor(series.length / 2)]!;
  console.log(JSON.stringify({label, size, samples: oldTimes.length, beforeMedianMs: median(oldTimes), currentMedianMs: median(newTimes)}));
}
