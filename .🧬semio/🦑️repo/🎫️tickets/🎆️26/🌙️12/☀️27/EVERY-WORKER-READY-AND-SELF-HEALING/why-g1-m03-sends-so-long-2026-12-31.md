# Why g1-m03 sends so long (31 December 2026, 14:25) – not solved

## Measured

- Rounds: 285 to 338 s all day until 13:30:54, then 924, 553, 467, 822 s. Almost all of it is the sending step.
- 14:06: processor 16 % busy, memory calm, 8.3 GiB free. 14:20: processor 66 % busy, load 9; 69 processes of Claude (12 at 14:06). Somebody works there again.
- Its log shows no error and no large file in that time.
- The progress counter stands still during the whole sending step, so it does not show which file it works on.
- g1-m06 reads the same store over the network and has rounds of 3 to 13 s. So the store alone is not the cause.
- 262 to 264 new files wait there for the check against git's history.

## Read in the installed source (commit d9a463a0f42)

- For a new file without a known base the program asks git for all paths ever committed (`committed_paths`), at most 10 s, then at most 64 files are checked one by one, together also at most 10 s. What is not done waits for the next round.
- If git's answer does not come in time, all new files wait.
- The list of all journals (0.37 GiB) is read anew from the store in each call that needs it.

## Ideas, none shown

- **Refuted:** one endless git command per round. The limit is 10 s.
- **Open:** the check is called anew for each batch of waiting files, so its 10 s add up. That would fit 300 s, and longer rounds on a busy machine. Not checked: how the waiting files are divided.
- Against a cost per file on g1-m15: its rounds fell while 244 files still waited (168 s at 06:33, 44 s at 06:44).

## What would decide it

- The five Staffage stages are live since 13:45:51. When g1-m03 has read that far, `still-asked-for.py m03 …` shows whether it leaves those 30 files alone.
- A look at how the waiting files are divided into calls, in the daemon's loop (`touched`, `retry`).
