# Warden process import recovery

The Warden loop imported `../📖️process/🟦️.ts` while that module was absent, breaking capacity status. A concurrent live update restored the extracted process module and registered it in the Warden code-digest source list; it preserves the prior process identity, locale and directory behavior and lazily requires gate status. This work did not overwrite that concurrent update.

The focused import smoke first failed because the module was absent and now passes. It exercises the loop and process exports, current process start and stop observation, explicit Warden directory and locale, source registration and real Warden code digest. A fresh `repo capacity status --json` exited successfully. No Warden bypass or restart was requested.
