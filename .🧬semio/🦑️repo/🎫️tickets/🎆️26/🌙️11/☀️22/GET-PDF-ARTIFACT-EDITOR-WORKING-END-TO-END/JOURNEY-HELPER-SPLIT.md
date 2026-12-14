# PDF Journey Helper Split

The five journey UI helpers and their click dependency moved unchanged from program-matrix into its dependency-light UI module; the matrix imports and re-exports them. Journey-kit imports this leaf, avoiding orchestration. A caller-supplied absolute browser directory is checked before use; absent a declaration, the original repository preparation path remains.

The exact journey-kit import passed with PLAYWRIGHT_BROWSERS_PATH=/Users/ueli/Library/Caches/ms-playwright and exposed all five helpers. The installed Playwright browser manifest names chromium-headless-shell revision 1248 and the corresponding macOS arm64 shell executable is present. No browser journey was launched by this repair.
