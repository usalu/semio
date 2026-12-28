# Desktop 3D and 5D opening diagnostic

Independent clean Chrome contexts opened the actual local static candidate at receipt SHA-256 `e292d57f6619038ee3abb7df33d87ca6c9ebf2fea0e97620401c12856a92774d`; the receipt remained unchanged. Run `20261227T145357112Z-66996-nasu9v` served the exact candidate on loopback. The scenario and receipt-pinning wrapper are `🧪️pages-dimensions-diagnostic.ts` and `🐍️dimensions-diagnostic.py`.

After 48 seconds 3D reported OS ready, with visible `window:block3d-world` and canvas containing the forest mesh identity and URL. The document opening cover still said the document was loading. The console reported `framework.panel.inspection` guest UI patch validation failure `unnamedControl` node 9 and a dropped refresh.

After 48 seconds 5D reported OS ready, visible canvases on `window:block5d-board` and `window:block5d-world`, and the world contained the same forest mesh. Its opening cover remained visible. Its inspector validation likewise failed on `unnamedControl` node 7 and refresh was dropped. These observations establish a shared stuck-cover condition and a simultaneous inspector fault; they do not prove one caused the other or that the visible mesh finished rendering pixels.

The full DOM observations and screenshots are in `🗑️generated/browser-failures/dimensions-894b584ec36e48b4ba34ce581a8e1768`. No canonical smoke, publication, or candidate file was changed.
