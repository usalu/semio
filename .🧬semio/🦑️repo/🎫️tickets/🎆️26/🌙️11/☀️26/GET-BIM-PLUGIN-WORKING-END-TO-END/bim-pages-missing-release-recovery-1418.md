# BIM Pages recovery when release assets stay missing

January 1, 2027, 14:18 UTC

Warmup already let people refresh when an immutable asset returned HTTP 404 or 410. If the refreshed page advertised the same missing assets, the next warmup kept offering the same refresh and hid the saved-document recovery link. The [startup producer](site/page-start.js) now records one requested refresh for the immutable asset list in tab session storage. If the same list still fails, startup shows the localized recovery panel and links to saved documents. A changed asset list can request a new refresh. A successful download clears the earlier attempt for that list.

The [language-neutral cases](site/page-start-expired-release.cases.json) and [JSDOM tests](site/page-start-warmup.test.ts) exercise the emitted inline module in two page instances sharing session storage. They cover different missing assets within the same list, reordered lists, a genuinely new list, and a later refresh after successful warmup. Run `20270101T141617033Z-75047-q9hm7s` reproduced the stalled recovery. Run `20270101T141835494Z-78482-qanev3` passed 97 tests and 700 assertions, including the compact release finisher, package producer identity, visual-review checks, and Pages promotion gates.

The startup file hashes to `62575e3bd3e581ca293af87a838c3367423bc22692795e88eaaacdb41f00f71c`. The current package producer hashes to `7da09c3f5db773a56a4f1483c86d0049c11d684851952c80a878fe9b518419f0`. The 158-path native source selection and live release owner remain canonical. Live check `20270101T141843592Z-78781-gwu8ey` confirmed the native job remains at FEM 2D workspace 3 of 9 and the browser remains queued. The final source receipt has not been produced. The [Pages checkout](/Users/ueli/Documents/bim.semio-tech.com) remained clean in `20270101T141737536Z-77291-2sarwp`.

Worker replacement protocol and Shell retained-owner recovery are under development in independent stages. Their focused checks do not prove positive mounted replacement or authorize selecting those stages.
