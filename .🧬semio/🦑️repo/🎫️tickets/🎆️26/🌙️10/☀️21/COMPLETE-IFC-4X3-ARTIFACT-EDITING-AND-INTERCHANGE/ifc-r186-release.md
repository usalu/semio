# Standalone IFC Pages R186

Staged and independently verified on December 29 at 14:04 UTC in the local Pages checkout. The build contains 8 static files and 6,470,519 bytes. Inventory SHA-256 `9a4c58e239a3ae295318639b2ac5dbbd9e2e09a6c487793ea54444c492123b2e`. Commit and push remain with the user.

The IFC4.3 inspector now exposes native mass and time occurrence properties with their IFC types and units. Eligible private properties use the existing typed editor and undo history. Shared properties remain visible and read-only. This build includes [R185's modal drop fix](ifc-r185-release.md) and [R184's cold preview improvement](ifc-r184-release.md).

- Authenticated Chromium displayed 12.5 kg and 2.5 s, edited them to 17.25 kg and 3.75 s, ran undo and redo, confirmed the shared mass property remained read-only and downloaded native IFC. WebIFC 0.0.81 independently verified both native value types and every other record in the 28-entity file. Numeric STEP spelling can normalize on export. The download was 1,758 bytes with SHA-256 `d23c986ea817ad0acbdfe305a18034d097202908eaf4421876bf0a49f8bc36ca`, receipt `20261229T140401413Z-41828-69be3g`.
- Ordinary JSDOM app and WebIFC checks passed `20261229T140412106Z-42084-4conig`, including invalid input refusal. Strict TypeScript passed `20261229T140412092Z-42085-1a3ay8`. The exact managed suite passed 81 checks and 767 assertions across 64 files in `20261229T140449222Z-44761-fg9rm4`, including native mass/time editing and modal drop. Independent receipt verification `20261229T140645890Z-58402-jzbzii`.
- Two-build authentication `20261229T140257520Z-35253-dmq5dv`, guarded install `20261229T140401413Z-41829-5btaat`, ordinary build `20261229T140412092Z-42086-dtizkm`, ordinary byte comparison `20261229T140418816Z-42270-3bzs6z`, stage `20261229T140419058Z-42275-ssuyfy`, independent checkout `20261229T140449225Z-44762-h9hsel`.
- The native component-site build and authoritative shared IFC editing remain open release gates.

## Second-engine check

Stock Firefox 162.0.1 passed native opening edits, Unicode IFCZIP path intake and conflicting-name refusal, duplicate GlobalId selection and native export on the exact R186 manifest. Run `20261229T140735287Z-59582-5c52q6`. The system WebKit test used a detached WKWebView and reached raster before its host deadline. It produced no conclusive WebKit product verdict or export in `20261229T141119387Z-65551-9wtone`.
