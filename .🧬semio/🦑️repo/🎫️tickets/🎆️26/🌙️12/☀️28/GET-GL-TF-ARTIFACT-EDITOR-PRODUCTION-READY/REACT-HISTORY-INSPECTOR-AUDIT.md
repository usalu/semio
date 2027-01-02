# React history and edit audit

Read-only source inspection; no test, build, source change or release-process inspection. No concrete glTF undo/redo or inspector edit bypass was established in this pass.

The 3D viewport batches arrow-key nudges for 300 ms (World3dHost/⌨️keyboard/🟦️.ts). Its capture handler flushes a pending burst when the next key is not a nudge (World3dHost/🟦️.tsx:514–525), including an accelerator chord delivered to the viewport. This is not sufficient by itself to prove end-to-end ordering with the shell's asynchronous history dispatch; a mounted test would be needed before reporting a race. History key routing and editable focus suppression are declared in ShellHost/⌨️window-scope/🟦️.ts. This pass did not establish that a glTF inspector field bypasses those guards.
