# Mounted renderer-neutral glTF decoders

The World3d HTTP parser now configures Draco and Meshopt on the same loader that owns its dependency-routing registration. It reads the original glTF extension declarations, imports only required renderer-neutral modules concurrently, and creates decoders only once imports settle. Cancellation during imports rejects without constructing a decoder; cancellation during decoding rejects the owner promptly and retires the decoder after outstanding work settles. Uncompressed input retains the no-import path.

KTX2 remains deferred on this route: the pre-Canvas parser has no exact renderer from which texture-format support can be established. The existing renderer-specific loader retains its KTX2 behavior.

The neutral JSON fixture and mounted parser Bun regression exercise plain input, mixed extension declarations, dependency reads through the registered plugin, concurrent import start, cancellation before and during decoding, and decoder disposal. SQLite independently derives the expected renderer-neutral decoder set from the extension fixture. The focused test passed with 26 assertions; the existing image cancellation regression passed with 16 assertions. Tests use mock decoder modules and a fake loader, so this is not a browser, real compressed asset, or bundler integration result. No native build or browser run was started.
