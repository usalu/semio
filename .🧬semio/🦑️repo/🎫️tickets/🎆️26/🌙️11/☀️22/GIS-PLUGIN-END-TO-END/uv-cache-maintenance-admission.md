# UV Cache Prune Admission

The managed command `repo tools exec --light uv -- cache prune` requested the default 3584 MB dependencies/build reservation even for `--help`. The canonical tool registry declared no `uv cache prune` capacity rule; `--light` does not waive the registry's declared admission. No documented registered lower-footprint route specifically for this operation was found.

The registry now classifies only the `uv cache prune` command prefix as the existing metered tool-query/script operation (512 MB at the recorded host scale). It does not mark the operation exempt. The default dependencies/build classification remains for `uv sync`, `uv cache clean` and the `uvx` command. The TypeScript and native Rust tool admission implementations already consume the same registry rules; no new runtime implementation was added.

Language-neutral capacity fixtures cover prune, --ci, help, clean, sync, and uvx; the TypeScript test uses Ajv and a SQLite case expression as independent oracles. Before the registry edit, `20261213T220732968Z-54969-7lqvez` failed on the actual dependencies versus expected tool-query admission. A read-only post-edit check with Ajv and SQLite passed all six vectors against the registry source. The registered Bun test green and native Rust admission fixture remain pending: the normal test retry `20261213T220759129Z-55203-82z1lp` refused because the installed repo contract was stale and automatically launched a detached self-reinstall (PID 55245), which waited for a quiet source tree. No prune was run.


After managed repo installation completed, the registered focused Bun policy test passed in `20261213T225105795Z-98192-a826g8` (1 test, 230 assertions). The actual safe `repo tools exec --light uv -- cache prune --help` in `20261213T225121269Z-98481-l03yoc` admitted tool-query at 512 MB and exited 0 after printing help. No prune was executed. Native Rust admission fixture remains unexecuted.
