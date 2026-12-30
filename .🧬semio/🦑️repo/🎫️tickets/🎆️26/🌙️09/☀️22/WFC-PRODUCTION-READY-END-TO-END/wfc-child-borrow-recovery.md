# Child borrow source recovery

The live child parent exactly matched authenticated g1-m18 SHA-256 `a949fbad0a5609d6271d482c818b572346752fd2f20b1e877c0187c25e2dd545`. Three missing owner files were read from that peer, independently checked against the supplied SHA-256 values, and created exclusively without overwriting existing files: runtime borrow module `9297cd0c6309696ac761151b365b586e8331e5b644497644a9daa7fbd0ac3fb3`, real test module `7fac14bfdda01476de46ca8007e1e0bbd16fb17dede77454f3d6ef588c05447c`, and CSV fixture `636dde9cfa92864f51e3ab4b62bf21f7c816b9ee8459ad98835bc1f17bff9f85`. Parent source was not modified.

The parent mounts the runtime and cfg-test modules and calls the recovered exact typed borrow signature; the fixture contains three cases and parses with their intended owner counts. Scoped `repo limits` reported zero near or over rows. No compiler or Rust test ran.
