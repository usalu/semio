# remainder-hardening

On top of image-remainders. Deletes nothing. `sh apply.sh` checks, `sh apply.sh --apply` applies.

The remainder report of `repo cache gc` can no longer end the run:

- a directory that vanishes while it is read (ENOENT) is skipped;
- one that cannot be read (EACCES, EIO, any code) gets one line "cannot be judged" with the code, English and German,
  and the report goes on;
- a directory whose image or mapping lease, or lane lock, is held by running work is left out;
- any other fault of the report block is written as one "cannot be judged" line.

Checks (tree copy): remainder law 13/13, cache gc 34/34, dedupe 12/12, names clean.
