# Built-in MP4 encoding

Installed Firefox 162.0.2 reported no support for any MP4 MediaRecorder MIME in Staffage, while WebM recording and canvas rasterization were available. Before the change the asset export capability returned MP4 unavailable. The same first-party H.264 encoder used by the planar playground now handles asset MP4 when the browser has the required frame tools and lacks native AVC recording. Browser-native recorders still take precedence. Both workflows share the frame decoder and reserve at most 128 MiB of worst-case encoded samples before rasterizing frames. The output reports the actual codec and lack of an alpha channel.

The focused capability and export regression first failed on MP4 availability and then passed. Native tests check the MP4 container signature, frame count, codec and cleanup of decoded bitmaps. The oversized-job regression confirms the encoder refuses to open the frame stream when the projected output is too large.

Installed Firefox exported the Walking Commuter's authored walk cycle at 12 fps over 0.5 s through asset detail using the first-party encoder. A separate WebKit browser decoded the 1,705,288-byte file at 512 × 360 pixels, measured exactly 0.5 s and found differing pixels at the two sampled times.

## Pages package verification

Installed Firefox 162.0.2 reported no native AVC recorder and downloaded the first-party fallback to its configured downloads directory. The downloaded file weighed 1,705,288 bytes. Independent WebKit decoding found 512 × 360 pixels, a 0.5-second duration and changed pixels across frames. The release includes the same fallback in Playground animation exports. Its native Chromium backend still produced a changing MP4 in the full touch scene probe.

The frozen source passed all 705 enabled React tests and the React TypeScript check. Simulated touch and installed desktop browser checks do not substitute for physical phone and tablet coverage.
