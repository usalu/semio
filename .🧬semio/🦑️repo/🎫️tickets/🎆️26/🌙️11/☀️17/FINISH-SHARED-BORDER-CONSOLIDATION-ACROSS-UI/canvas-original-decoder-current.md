# Canvas original decoder verification

The shared static image reader now exposes the existing decoder's dimensions contract. The WGPU worker test exercises both GIF and WebP with the production metadata reader. Its rendering double uses a Blob with the same byte read method as the browser and verifies one read, one draw, and prompt retirement of the decoded bitmap. The suite previously failed when the rendering double returned a JSDOM Blob without this method.

Six decoder and original-port tests passed together. Sharp independently recognized both fixtures, matched their dimensions, and rendered each to PNG. The three changed TypeScript roots passed the repository compiler check. The worker suite is registered for the normal WGPU test target.
