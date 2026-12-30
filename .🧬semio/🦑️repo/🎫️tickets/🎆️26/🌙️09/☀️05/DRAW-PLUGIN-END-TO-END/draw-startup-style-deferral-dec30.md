# Defer verified Draw startup styles

The release HTML previously requested its stylesheet as soon as the page loaded, while the verified startup download also included that file. The duplicate request was visible in the source path. It did not establish how many bytes a real browser transferred, since its HTTP cache can reuse the response.

The pack now parks the exact stylesheet links covered by the startup witness. When the editor starts, the launcher restores those links and warms the entry module in parallel. It waits for the styles to load or fail, with a three-second fallback so a stalled stylesheet cannot hold the editor indefinitely. Offline preparation and Open online both use this startup path. The independent Pages verifier compares both launch pages against the stylesheet links in the issued Vite HTML.

The neutral HTML fixture first failed because the stylesheet remained active in the packaged page. The browser model covers load, error, and timeout before editor entry. All 97 focused release, launcher, and offline tests passed. The controlled release passed inventory and digest-pinned temporary promotion, and the verifier rejected a recovery page changed back to request a stylesheet early. No live startup timing improvement is claimed.

The [type-ahead fix](draw-type-ahead-limit-dec30.md) keeps rejected buffered text available to copy or discard. Twenty-five relevant mounted tests passed. The official build jobs were still in host memory admission, and the Pages checkout still contains the previous preview.
