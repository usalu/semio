#!/bin/sh
# 🪁️ Runs a build in its own session, so a signal to the calling shell's process group does not reach it; writes "exit N" to the log: detach.sh <log> <command...>
L=$1; shift
exec perl -MPOSIX -e 'my $l = shift; exit 0 if fork; POSIX::setsid(); $SIG{HUP} = "IGNORE"; open(STDIN, "<", "/dev/null"); open(STDOUT, ">", $l); open(STDERR, ">&", \*STDOUT); system(@ARGV); printf STDOUT "exit %d\n", $? & 127 ? 128 + ($? & 127) : $? >> 8;' "$L" "$@"
