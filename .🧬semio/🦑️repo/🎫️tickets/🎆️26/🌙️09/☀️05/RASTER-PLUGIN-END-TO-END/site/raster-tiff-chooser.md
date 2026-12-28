# TIFF chooser gate

Run `repo tools exec bun -- site/raster-tiff-chooser.ts <packed-site>` from the ticket root. This standalone gate enables a real Playwright file chooser and uses Sharp to encode and decode its TIFF fixture. Ordinary smoke retains the harness file-input seam; this opt-in does not alter it. The gate has not been run against a candidate. BMP was not added because Sharp and browser canvas do not provide a BMP encoder.
