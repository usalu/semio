# Focus window recovery

Restored only the absent ShellHost focus-window/application.ts from authenticated fleet peer g1-m21: 7,383 bytes, SHA-256 b28bf4dce7197d0b801d0b619fe1a071abbffdd85245bcc11cf19697286398dc. Peers g1-m15, g1-m16 and g1-m18 reported it missing. Both current importers match the exported function and its return variants; all eight relative imports exist and the ShellHost imports contain the expected named symbols. The exclusive create refused overwriting an existing file.

Focused Bun test: 3 passed, 8 assertions (spawned window open, unresolved refusal, existing window raise). Vite/browser linking was not run.
