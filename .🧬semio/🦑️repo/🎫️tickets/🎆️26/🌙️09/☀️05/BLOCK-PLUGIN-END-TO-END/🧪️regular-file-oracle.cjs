/** 🧪️ Independent fs-extra file-type oracle for the shared native opener cases. */
const fs = require('fs-extra');
const path = require('node:path');
const fixture = require(path.resolve('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📦️native-archive/🧪️regular-file.json'));
const dir = path.join(__dirname, '🗑️generated', 'regular-file-oracle-native');
(async () => {
  if (process.argv[2] === 'setup') {
    await fs.ensureDir(dir);
    await fs.writeFile(path.join(dir, fixture.regular), 'sample');
    await fs.ensureDir(path.join(dir, fixture.directory));
    await fs.ensureSymlink(path.join(dir, fixture.regular), path.join(dir, fixture.alias));
  } else {
    try {
      for (const [kind, expected] of Object.entries(fixture.expected)) {
        const actual = (await fs.stat(path.join(dir, fixture[kind]))).isFile();
        if (actual !== expected) throw Error(kind + ' mismatch');
        console.log(kind + '=' + actual);
      }
    } finally { await fs.remove(dir); }
  }
})().catch(error => { console.error(error); process.exitCode = 1; });
