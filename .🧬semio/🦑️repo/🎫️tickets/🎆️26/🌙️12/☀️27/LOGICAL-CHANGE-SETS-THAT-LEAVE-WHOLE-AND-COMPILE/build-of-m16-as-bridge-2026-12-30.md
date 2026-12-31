# Could g1-m16's sync build be the bridge? (30 December 2026, 18:48)

For the main session and the user. **Nothing is proposed for installing tonight; `holds.json` stays.**

- Question 3 on the user's page asks for a yes to a new sync program that has never run on a worker. There is a second candidate: build `48ceffa6`, which runs on g1-m16 alone since 24 December, 10:15 (measured from its status).
- **Measured on 30 December, 18:20:** g1-m16 sends and receives, its `publish` step takes at most 1 s, it had every one of 45 new files. The five other sending machines read, all on `e13d499a`, take 36 to 162 s and lacked 12 to 30.
- **Read in nearby commits, not in the build itself:** it asks git only for the files concerned, and sends in slices.
- **Not known:** whether m16 is quick because of the build or because it holds few unsent files; why the build was given to m16 alone; whether it treats unsent work better or worse than `e13d499a`. Its rule for setting old texts aside after a restart was not compared. Any change of program is a restart, and that is the moment unsent work is at risk.
- **Before it could be asked as a question:** compare the two builds in the scratch trial (`base-trial.sh`, 15 rows) with many unsent new files, look for the reason it stayed on m16, and copy the machine in question completely.
