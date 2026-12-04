# Localized oversized Viewer Copy

Recorded 2026-12-04 06:30 CET.

The mounted Firefox scenario now requires the React shell’s transient notice with code `clipboard.copy.too-large` and the exact declared message. It exercises the oversized archive on the English and German Viewer controls and requires zero clipboard writes after both actions. It dismisses the first notice before switching languages. The smaller archive still checks one clipboard write against the native byte length and digest in each language.

The scenario preflight validated 18 steps in two cases and staged two sample fixtures. An independent Node check executed both generated refusal expressions and verified success for their exact localized message and code. It verified refusal of a raw internal error, the other locale’s message, a foreign code, and any clipboard write. These are harness checks. The current mounted run awaits the V8 publication pair and the native Viewer archives.

At 2026-12-04 06:51 CET, the mounted V9 Viewer controller was relaunched with `--expect-cancel` while it still had no browser or preview child. V9 source and compilation and the cold test controller kept their custody. The mounted run now requires the real Cancel button and associated progress node for the 200-step Copy, retirement of that operation and zero clipboard writes, and a fresh successful Copy before it exercises localization. Chromium follows the replacement mounted controller. The cancellation-enabled preflight staged 20 steps in two cases. The Node predicate check accepted an exact retired control and rejected missing progress, delayed retirement, and an unexpected clipboard write.
