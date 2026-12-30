const { spawnSync } = require('node:child_process');
const file = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/🔠️case-fold/🦀️.rs";
for (const args of [['--crate-name','unicode_fold_parse','--edition=2021','-Zparse-crate-root-only=yes',file], ['--crate-name','unicode_fold_tests','--edition=2021','--test','-Zno-codegen',file]]) {
  const result = spawnSync('rustup', ['run','nightly-2026-07-20','rustc',...args], { encoding:'utf8' });
  if (result.error || result.status !== 0) throw result.error || Error(result.stderr);
}
console.log('Pinned Rust parsed the exact source and type-checked its tests without code generation');
