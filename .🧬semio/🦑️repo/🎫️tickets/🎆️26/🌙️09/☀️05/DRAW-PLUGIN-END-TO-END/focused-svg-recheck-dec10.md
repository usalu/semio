# Focused SVG Recheck

Source-verified component c47ba98e37a5382c39cba486f4806cfae5cbcfd944d0614e7b679a81df4666c0 on existing host 6075. The initial driver waited without a browser child; after the German report existed, restarting the owned driver admitted the workload.

The broad workload exited 0. Attached persisted-document replacement operation 61 progressed to 23790/23790 and acknowledged. SVG imports of 48, 192, and 768 shapes reached ready and acknowledged: operations 330 (2396/2396), 443 (1800/1800), and 521 (2379/2379). Operation 330 briefly reported 131/139 while replacement 1024 awaited initializer worker admission with a one-item local grant, then completed. No sustained archive failure was observed in this run.

Strict mixed SVG raster check passed. JPEG diagnostic again failed with original media transfer and retirement fault. After camera source changes, the German Viewer acceptance passed all eight cases including Viewer example switch and Editor restoration; component identity was verified before and after. Vite served scene code containing registerCameraPublication and cancelCameraPublicationRef; scene source SHA-256 3d0ff805a72a67f2d561df8f6d19bf3d2ed1da97852bdddcaeec9e1ca02c2d07.

English Viewer acceptance at 19:10–19:11 UTC also passed all eight cases, including example switch and Editor restoration; German had passed the same eight at 19:06 UTC. Both verified component c47ba98e before and after against strict host 6075. Before English launch no competing Playwright process was found. During English run Vite served scene SHA-256 954e9166730a33b1b246e6e3bf4a9d3c9559e4e1bb263fd9e01ecb34cbe52bfc with registerCameraPublication and cancelCameraPublicationRef; source SHA-256 3d0ff805a72a67f2d561df8f6d19bf3d2ed1da97852bdddcaeec9e1ca02c2d07.
