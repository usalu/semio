# Retained R78 official host second retry — 2026-12-09

After the missing consent-door Cargo manifest appeared, one fresh `repo --tool=semio run @semio-tech/framework-os-dev:serve-stdio-pdf-1-7-react-prototype --exclude-dependencies --skip-cache --language=en --output=stream` attempt ran with HMR off. It passed the earlier Cargo manifest check but exited 75 in graph planning: the captured consent blocked owner `🚧️blocked/🟨️.mjs` imports missing `🚧️blocked/🧬️schema/🔣️.json`. One unrelated document unit test changed on the live tree during this run.

No server started, no official instance or readiness origin was issued, and no byte comparison could be performed. No host remains running. The generated log is `🗑️generated/official-host-r78-retry2.log`. The retained R78 proof remains historical and does not establish current-source behavior.
