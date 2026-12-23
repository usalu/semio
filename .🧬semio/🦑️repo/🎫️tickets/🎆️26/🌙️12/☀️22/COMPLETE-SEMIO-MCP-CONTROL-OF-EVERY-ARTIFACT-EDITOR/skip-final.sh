#!/bin/sh
# ⏭️ A RUSTC_WRAPPER that compiles everything but the final cdylib of $NATIVE_SKIP_CRATE, so that a later Cargo run links that one crate alone with all its job-server threads.
rustc="$1"; shift
case " $* " in
  *" --crate-name $NATIVE_SKIP_CRATE "*) case " $* " in *" --crate-type cdylib "*) echo "error: final link of $NATIVE_SKIP_CRATE left for its own run" >&2; exit 1;; esac;;
esac
exec "$rustc" "$@"
