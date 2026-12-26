#!/bin/sh
# ⏱️ A rustc wrapper for the link run: the crate named by NATIVE_TIME_CRATE runs under /usr/bin/time, which writes its peak memory and seconds to NATIVE_TIME_FILE; every other crate runs as is.
rustc="$1"; shift
case " $* " in
  *" --crate-name $NATIVE_TIME_CRATE "*) [ -x /usr/bin/time ] && /usr/bin/time -l -o /dev/null true 2>/dev/null && exec /usr/bin/time -l -o "$NATIVE_TIME_FILE" "$rustc" "$@" ;;
esac
exec "$rustc" "$@"
