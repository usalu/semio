# glTF Pages deep-link and rejected-file verification

The browser release smoke now opens a separately encoded deep link in a fresh German-language browser context. It requires the expected navigation HTTP 404, the editor ready marker, a visible scene canvas, the localized Open Files action by accessible name, the original path/query/fragment, and clean asset requests and JavaScript execution. The ordinary English root load still requires HTTP 200.

The same language-neutral route fixture drives an independent JSDOM check against the actual local Pages-style server and generated fallback HTML. It passed HTTP status, unchanged URL, document base URI, domain-root module resolution and asset availability. This check uses a minimal module. The built glTF editor still needs the Chromium run.

The smoke also opens an independently validated short-BIN GLB after dismissing the preceding JSON-import notice. It requires a fresh refusal and a byte-for-byte unchanged export of the open document. The shared GLB fixture encoder produces the same file for the Khronos check, which found exactly one error, BUFFER_BYTE_LENGTH_MISMATCH. The browser test has been authored and its input check passed. The browser itself still requires the complete release bundle.
