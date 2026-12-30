const assert = require("node:assert/strict");
const {queue, gitStatus, protectedPaths, expected} = require("./held-queue-working-delta-cases.json");
const fold = path => path.normalize("NFC").toLowerCase();
const touches = (path, other) => path === other || path.startsWith(other + "/") || other.startsWith(path + "/");
const working = gitStatus.flatMap(([, target, source]) => source === null ? [fold(target)] : [fold(target), fold(source)]);
const protectedNames = protectedPaths.map(fold);
const actual = queue.filter(({path}) => {
 const name = fold(path);
 return name.split("/").every(part => ![".git", ".cache", ".claude"].includes(part)) &&
        working.some(other => touches(name, other));
}).map(({path, operation}) => ({path, operation: operation[0], alreadyDeferred: protectedNames.some(other => touches(fold(path), other))}));
assert.deepEqual(actual, expected);
console.log(actual.length, "independent Git working-delta intersections");
