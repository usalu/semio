# The whole graph read on the hub, 1 January 2027

One line every 15 minutes. Stop: create the file `whole-read.stop` beside this page.

- 05:45 stage not live, starting at the latest time
- 05:45 started, pid 26826
- 05:54 asks the host for up to 9 helpers, 9 min after the start
- 06:00 ended, exit 130, after 16 min; last None
- 06:03 stopped from outside (SIGINT) for three landings, as the coordinating session had decided; starts again when fast-landings writes "begin"
- 06:04 comes once after the round of the day, by the coordinating session; expected 2 to 3 h if its main process gets a whole core
- 09:00 stage live, waiting 150 s for the pools
- 09:02 started, pid 52450
- 09:08 asks the host for up to 9 helpers, 6 min after the start
- 09:21 watching the running read, pid 52450, started 09:02
- 09:21 asks the host for up to 9 helpers, 19 min after the start
- 09:21 1 of 6103 (present 0, fetched 0, made here 1, running 17); helpers busy/idle/starting ?; 0 a minute, 99.0 h left
- 09:36 215 of 6103 (present 103, fetched 63, made here 49, running 27); helpers busy/idle/starting ('4', '0', '0'); 14 a minute, 6.9 h left
- 09:40 watching the running read, pid 52450, started 09:02
- 09:40 asks the host for up to 9 helpers, 38 min after the start
- 09:40 223 of 6103 (present 103, fetched 63, made here 57, running 27); helpers busy/idle/starting ('4', '0', '0'); 0 a minute, 99.0 h left
- 09:47 STOPPING: asked by file
- 09:47 ended, exit not known (attached), after 45 min; last (272, 6103, 103, 70, 99, 27)
- 09:47 STOPPED by the five-hour rule: 272 of 6,103, about 9 a minute since the first project at 09:18 (11 hours). The cause was memory: the read held 8.6 GB with eight helpers, the hub compressed and decompressed about 100,000 pages a second, and the whole read got 0.56 of a core. After the stop 0 and 1,200 pages. Next time three helpers, and the stages that touch the shared closures land first.
