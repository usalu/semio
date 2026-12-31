# ▶️ Start lines of the first group (31 December 2026, 16:13)

From `/Users/ueli/Documents/semio`, with `P` = this folder, `S` = `~/.local/share/semio/play-whole-folder` (LTO off, see `finish-source.py`), `W` = the machine. Only by the word of `remote-exec`. Output folders must not exist.

1. stdio-media alone, no describing (peak and time of the plain build):
   `CARRIED_MEMORY=3200 CARRIED_SECONDS=5400 $P/carried-component.sh $W $S 🌎️hub semio-hub-stdio-media-component $P/🗑️generated/first-1.log ~/.local/share/semio/play-first-1`
2. the same with describing (its crates come from the store then; new are the tool's 395):
   `CARRIED_MEMORY=3200 CARRIED_SECONDS=5400 $P/joint-components.sh $W $S 🌎️hub semio-hub-stdio-media-component $P/🗑️generated/first-2.log ~/.local/share/semio/play-first-2`
3. stdio-binary: as 2 with `semio-hub-stdio-binary-component`, `first-3`
4. stdio-image: as 2 with `semio-hub-stdio-image-component`, `first-4`

The exact command behind line 1: `repo --language=en fleet run --on $W --memory=3200 --seconds=5400 cargo carried --platform=darwin-arm64 --source=$S --action=build --configuration=release --target=wasm32-wasip2 --lib --packages=semio-hub-stdio-media-component --output=~/.local/share/semio/play-first-1 🌎️hub`; line 2 adds `--artifact-tool=plugin-describe`.

- Why 1 before 2: the describing tool is a native program that no worker has measured; its final step may be planned above 3,200 MB and would then wait without end like the wasm library did. In 1 that cannot happen, and its crates are not lost.
- 90 minutes, because the first run with the cache is slow (glTF: 13 min 49 s with, 5 min 34 s without) and a job that hits its limit returns nothing.
- The first start sends the source: 596 MiB, so about a minute or more before the job reaches the machine (the tiny one, 1 MB, took 3 s).
- After each: seconds, crates and lanes by `carried-logs-compared.py`, peak of the final step, free disk before and after.

17:17, with `remote-exec`: no `--parallelism=1` any more (it became Cargo's `-j 1`). Without a number the plan of the machine decides, up to six units at 3,200 MB, two if somebody works there. A final step predicted at about 3,072 MB waits for the others and runs alone; that is read in the broker, line 2 is the first proof.
