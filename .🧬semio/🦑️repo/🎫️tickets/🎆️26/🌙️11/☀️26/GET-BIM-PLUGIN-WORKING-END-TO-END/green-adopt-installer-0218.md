# Green installer modes and active processes

The source mode selected by `SEMIO_REPO_INSTALL_SOURCE=adopt repo run repo-mcp:install` does not fall back to compilation if no candidate can be adopted. It is not a strict compatibility-only mode: when the initial selector refuses for incompatibility, the owner explicitly retries with that predicate waived before its adoption-only refusal. The `green` mode preserves the compatibility predicate but compiles on failure to restore an acceptable generation. No supported mode was found that combines strict current compatibility with refusal to compile.

The installer publishes an active generation pointer and later repo invocations can use the new generation, while already running processes retain their loaded executable. Installation also requests the graph service start and can stage a new fleet daemon binary when this machine is a release origin; therefore current browser process isolation from future helper and service operations is not guaranteed. No installer was run.

Sources: `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts:129–183`, `💻️client/🔌️mcp/🔨️build/📦️release/🟦️.ts:245–264`, and `💻️client/🔌️mcp/📥️installation/🟦️.ts:28–33,71–89,97–147` under the repository product modules.
