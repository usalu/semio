# Counterclockwise Rotation in the React Editor

Headed Chromium run `20261213T165806294Z-17270-2rdtur` passed on 6186. The public 90° counterclockwise rotation of an asymmetric 32 × 32 image matched the full 512 × 512 Sharp-decoded RGBA export. The oracle independently mapped each destination (x, y) to source (31 − y, x). Undo restored the exact original and Redo the exact rotated image, whose PNG SHA-256 was `27bcbaa1b0eab43edb6fb55ed68d46009df5cce3a2d2b35b640c2f3a391dc3eb`. [Browser test](counterclockwise-rotation-exact-browser.ts).
