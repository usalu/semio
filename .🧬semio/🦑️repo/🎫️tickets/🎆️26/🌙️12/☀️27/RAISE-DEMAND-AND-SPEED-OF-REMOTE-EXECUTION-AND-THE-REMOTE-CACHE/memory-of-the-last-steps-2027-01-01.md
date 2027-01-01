# What the last steps of a component really need, 1 January 2027

Peaks as the Macs themselves noted them in the logs of carried jobs (`[unit-cache] unit … peaked at`), release, `wasm32-wasip2`. A Mac names a peak only above its budget: 1,536 MB for a library, 4,096 MB for a final link. So a link that is not listed needed at most 4,096 MB.

| Unit | Kind | Peak in MB | Booked |
|---|---|---|---|
| `semio_hub_mathematical_component` | link | 4,676 | 4,000 |
| `semio_hub_stdio_binary_component` | link | 4,187 | 3,200 |
| links of stdio-media, -documents, -text, -video, nest, stdio-bim, stdio-pdf-1-4 | link | not named, so at most 4,096 | 3,200 |
| `semio_hub_stdio_bim` | library | 4,108 | 3,200 |
| `semio_hub_stdio_video` | library | 3,064 and 3,538 | |
| `semio_hub_stdio_media` | library | 2,922, 2,960, 3,355 | |
| `semio_hub_stdio_binary` | library | 3,002 and 3,252 | |
| documents, already split: docx, pptx, idml | library | 3,136, 3,086, 1,925 | |
| image, already split: bmp, jpg, gif, png, svg, tiff | library | 1,841 to 2,262 | |
| text, already split by format and kind | library | 1,643 to 1,879 | |
| nest, already split | library | 1,748 to 1,882 | |

## Read from it

- The guess for an unknown link on g1-m10 was 3,996 MB, 1.15 times a median of about 3,475. The true peak of `mathematical` was 4,676. **The guess was too low, not too high.**
- The median of 3,475 comes from the three links g1-m10 had measured. With 305.8 MB for mathematical and 194.2 MB for stdio-binary, peak and file size rise together. Three points at most, so this is a hint and no law.
- Splitting a library brings its parts to 1.6 to 2.3 GB, except docx and pptx. It does not make the link smaller.

## Not known

The peaks of the links below 4,096 MB, one by one. The Macs keep them in their own caches, which are closed to us on purpose.
