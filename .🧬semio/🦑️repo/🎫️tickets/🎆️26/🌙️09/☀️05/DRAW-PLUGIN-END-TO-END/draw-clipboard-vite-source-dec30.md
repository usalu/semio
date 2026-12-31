# Draw clipboard localization build verification

The Draw Pages build now records ordinary authored JSON imports at Vite's pre-transform boundary. It checks the bytes Vite received against the file, records the file digest, and rechecks the file before issuing the private source witness. The normal Vite JSON loader still performs the transformation. Queried modules such as a raw JSON import retain their existing handling.

Draw's required source roster includes the JSON used by the clipboard chooser. Both the browser pack and independent Pages verifier reject witnesses missing this file or recording stale bytes. The witness format stays at version 2 because the row shape is unchanged. The Draw-specific minimum rises with the required source roster. The separate glTF owner remains covered by its own source requirements.

- The real Vite fixture first failed because the ordinary JSON import was absent from the source witness (`20261230T185244191Z-57258-xf1naw`). The independent verifier first refused the JSON path (`20261230T185239801Z-52995-3qvtyk`).
- The Vite and browser pack tests passed with 11 tests and 125 assertions (`20261230T185315766Z-86865-qze8qu`). They check the raw-import behavior, exact recorded bytes including a BOM, the required roster, and changed source and output rejection. The independent Pages policy passed three tests (`20261230T185315764Z-86864-tzim33`), including missing and stale clipboard labels.
- An isolated Vite probe compiled the actual chooser source and its JSON import (`20261230T185436583Z-66465-yag2d9`). It verified the exact JSON digest and both languages in the emitted JavaScript. Unrelated imports were stubbed in this probe.

The native producer, frontend producer, staging, browser acceptance, and promotion were confirmed live (`20261230T185436578Z-66466-0dkknr`). The exact candidate is still absent and the Pages checkout still contains the preview. The [trusted clipboard audit](draw-trusted-clipboard-isolation-dec30.md) records the remaining native paste gesture check and the environment needed to run it without using the host clipboard.
