# Clear Pixels in the React Editor

Headed Chromium run `20261213T165902079Z-17888-cdno7l` passed on 6186. The public Inspection menu cleared the selected asymmetric 32 × 32 image with no pixel selection active. All 512 × 512 exported RGBA pixels were transparent with zero RGB. Undo restored the complete original and Redo restored the complete cleared image. The cleared PNG SHA-256 was `e0886665b8879a6944b69f99cefded0d9445290797ccabf6c4ad9865ff786bd4`. Existing Wand coverage tests Clear on the final intersected selection separately. [Browser test](clear-pixels-exact-browser.ts).
