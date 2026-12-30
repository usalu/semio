# Cold 404 release gate

The installed older preview's `404.html` has no base element and contains relative favicon references. The current generator adds `<base href="/">` and noindex, but the independent release verifier previously did not check them. It now requires exactly one root base and a robots noindex token on `404.html`. It does not navigate or rewrite the requested pathname.

A neutral five-case fixture first demonstrated four false passes (`20261230T040131858Z-9327-6jtkf2`), then passed the Python gate (`20261230T040147533Z-17978-878828`) and an independent JSDOM check (`20261230T040204738Z-26368-vq2sil`). JSDOM additionally checked that a nested pathname is preserved while a relative icon resolves from the root. The controlled staging, promotion and installed-byte fixture passed `20261230T040147532Z-17979-blcbxb`. No live site or real browser was changed.
