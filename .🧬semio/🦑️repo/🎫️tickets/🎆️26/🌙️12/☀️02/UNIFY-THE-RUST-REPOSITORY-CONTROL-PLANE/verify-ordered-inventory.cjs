const {createRequire} = require("node:module");
const micromatch = createRequire(process.cwd() + "/package.json")("micromatch");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const fixture = JSON.parse(fs.readFileSync(process.argv[2], "utf8"));
const paths = fixture.files.filter(path => {
    let ignored = false;
    for (const rule of fixture.ignore) {
        const rescue = rule.startsWith("!");
        if (micromatch.isMatch(path, rescue ? rule.slice(1) : rule, {dot:true})) ignored = !rescue;
    }
    return !ignored;
}).sort();
assert.deepEqual(paths, fixture.visible);
console.log(paths);
