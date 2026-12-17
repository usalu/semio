# Busy Image Cache Reset

The host reclaim log shows inactive Rust reset entering exclusive image retirement, then attempting to detach while a Bun fleet uploader held the mount open. The detach retry loop kept the exclusive image lease, delaying readers.

Inactive resets now check macOS mount holders before queuing the image lease and again under exclusive custody before retirement capture. A busy or unavailable census defers retirement; no service or process is interrupted. The nonwaiting precheck avoids the observed queue, while the custody check covers holders appearing during admission. An unleased OS handle can still appear after the second check; the existing detach mechanism remains responsible for that race.

The focused Bun policy test passes for a busy image, an idle image, census failure, and a non-macOS platform. Live GC was not run against the shared image.
