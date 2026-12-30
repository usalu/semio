# Preview 092 cold browser response inventory

An isolated Chromium visit to staged channel 28 build `092ea801f1906400` at `/poc/`, at 390 px, recorded four successful same-origin cold responses. The document was 2,962 bytes, CSS 450,785, JavaScript 759,712 and one WOFF2 font 15,364. The four response bodies totaled 1,228,823 bytes. Resource Timing counted another 1,200 bytes of browser-assigned overhead. The local server did not encode the entries, so these numbers do not estimate compressed Pages bandwidth.

CSS and JavaScript requests started 5.6 ms into the loopback navigation. Their bodies finished around 9–10 ms and the first WOFF2 body at 59 ms. The two preview controls were ready at 106 ms in that run. Other independently launched local passes observed 222–281 ms in Chromium and 580 ms in WebKit. These are isolated loopback samples under different host conditions. No production latency conclusion is drawn.

Resource Timing also recorded four additional WOFF2 paths with zero transferred bytes after the browser was disconnected during interaction. The preview controls and assertions still passed. For a service-worker offline checkpoint, the CSS-referenced font closure matters beyond the single font successfully fetched in this particular initial display. This report does not count those disconnected requests as successful responses.

[Exact response and Resource Timing witness](🗑️generated/proof-092ea801f1906400/preview-response-evidence.json), [managed raw proof](🗑️generated/preview-trial-pinch-28-waterfall.log).
