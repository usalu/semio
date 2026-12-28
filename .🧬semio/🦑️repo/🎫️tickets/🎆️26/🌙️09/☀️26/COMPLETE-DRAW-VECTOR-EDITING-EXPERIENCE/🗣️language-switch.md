# 🗣️ Language switch in the top bar

The shell already chooses the language on first visit (`🏛️ShellHost/🟦️.tsx`, `FrameworkOsShell`): brand lock, else the remembered `ui.chrome.locale`, else the requested or browser language if German or English, else the picker asks. Switching the preference re-renders the texts without remounting the shell.

Missing was a visible switch. New: `🧱️elements/🌐️LanguageSwitch` (two buttons DE/EN, `aria-pressed`, hidden when the brand locks the locale). `🧾️edits/language-switch.json` mounts it in the navbar of every app, desktop and mobile, committing `setLocale` through the shell's one preference commit (so it is remembered and, signed in, synchronised).

Not verified in a running page: that a switch keeps the selection (by reading, nothing remounts).
