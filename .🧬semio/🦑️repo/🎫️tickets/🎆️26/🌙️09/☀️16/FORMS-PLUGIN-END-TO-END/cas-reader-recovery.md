# Packed CAS reader recovery

The live CAS store and sync modules import missing `🏗️build/🗄️cas/🗜️packed/🎓️reader/🟦️.ts`. The g1-server copy hashes to `c9aa1c482101aacabdb106fd81d59fec47cfff641590e95c0a147b5f29182ef3` and both importers match local exactly (`20261227T035850778Z-5483-ncrde9`, `20261227T035900566Z-5948-fexor3`). The source was restored with digest, path and exclusive-create checks (`20261227T035907398Z-6158-ze8n37`).

No adjacent reader tests existed locally or on g1-server. A neutral ticket fixture tests missing and invalid generation, plain-only, valid packed and wrong-version records. The actual reader import passed and its five assertions passed (`20261227T035939353Z-7349-yypy42`, `20261227T040001925Z-8166-tfd896`). No heavy build was started.
