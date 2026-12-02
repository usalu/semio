# Managed Node output in the sandbox

The managed Node executable reports v24.15.0 and propagates the native argument assertion and explicit exit code 7. A probe that writes through Node's ordinary stdout and stderr streams loses both messages, even after waiting 300 ms. The Node stream callback reports success. A direct synchronous write through the same file descriptors reaches the managed output.

The managed child sees sockets on file descriptors 1 and 2, which Node represents as bare Writable streams in this sandbox. The same native executable, run through the command environment's ordinary FIFO descriptors, uses its normal writable socket wrappers and prints console output. No Node options were injected. The repository launcher maps its inherit mode to captured and forwarded child pipes to avoid modifying the parent's descriptor flags. It exposes no ordinary FIFO option for those child output streams.

The raw validation and browser smoke probe now write their short evidence lines with Node's synchronous descriptor API. The managed runner subsequently printed both successful V8 validation lines. The broader process transport implementation is unchanged.
