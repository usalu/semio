# Saved Energy thumbnail acceptance

The [browser scenario](acceptance/scenarios/96-saved-picture.ts) opens BESTEST 600 in a fresh browser profile, authors and saves an edit, and opens **Documents in this browser**. It locates the active saved row by its documented accessibility state and reads its displayed blob image. The browser rasterizes the image into a fixed canvas and the independent `pngjs` decoder provides the RGBA bytes. A uniform or empty image is rejected.

The second save adds the separate zone from the shared static-site fixture. The test requires the same document key and different decoded pixels. A reload must preserve both the authored zone and exactly those pixels. Browser storage is accessed through the editor and library UI throughout.

The repository-managed module load passed in `20261228T015745966Z-99350-d8qdvd`. The current release still needs an end-to-end run with the mounted native Energy `image:out` export.

Run the production candidate with the existing acceptance driver and select `96-saved-picture`. The driver includes the boot and console checks automatically.
