# Mounted pair handoff source review

Read-only inspection of the live paired hydration, mounted admission and lifecycle cleanup. No Rust compiler or native tests were run.

- The funded head offer uses admit_work_step; its budget checks positive item credit as well as copy, capacity, release and depth. Hydration receives the original head before the local is dropped. Existing synchronous head decoding remains a separate bounded-work limitation.
- The pair is moved only at CloseEnvelopeOwners, before generic catalog close, under authority, recipient vacancy and move/capacity grants. Admission retains the original pair and head across resumable constructor denial.
- Cancellation drives construction/job close through the context first; value cleanup retains the original catalog to retire a head snapshot, and terminal removal accounts for the admission box. Original head retirement initially omitted one parent depth from its demand despite passing a nested effect; reported to the mounted owner.
- The shared ActorId is SharedUtf8; a tentative allocation concern based on a different database ActorId was withdrawn.
- Rust tree-sitter parsed the reviewed hydration step, finish, lifecycle, document facade, mounted ladder and test source without errors. It reports an error in the archive source at the pre-existing generic associated type where clause (rows 145–151); the grammar may not support it. This does not substitute for Rust type checking or cancellation/receipt tests.

The read-only syntax check was run with the existing Node REPL using this script, with the selected source paths in paths:

```js
var fs = await import('node:fs/promises');
var mod = await import('node:module');
var req = mod.createRequire(nodeRepl.cwd + '/package.json');
delete req.cache[req.resolve('web-tree-sitter')];
var Parser = req('web-tree-sitter');
await Parser.init();
var lang = await Parser.Language.load(nodeRepl.cwd + '/node_modules/tree-sitter-wasms/out/tree-sitter-rust.wasm');
var parser = new Parser();
parser.setLanguage(lang);
for (var path of paths) nodeRepl.write([path, parser.parse(await fs.readFile(path, 'utf8')).rootNode.hasError()]);
```
