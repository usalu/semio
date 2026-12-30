#!/bin/sh
# 🩺️ usage: check-libraries.sh [<norm>…]: type checks every library of each norm workspace of ~/norm-frozen and of the shared plugin workspace, keeping going past errors.
T=$(cd "$(dirname "$0")" && pwd)
[ $# -gt 0 ] || set -- shared 1990 1991 1992 1993 1994 1995 1996 1997 1998 1999 din16798 din18599 din4108 iso16757 vdi3805
for n in "$@"; do
  case $n in shared) parts="^semio-s-plugin-norm-.*" ;; *) parts=. ;; esac
  RUN=check GRANT=2600 JOBS=2 python3 -I "$T/norm-tests.py" "$n" "$parts"
done
echo CHECK DONE
