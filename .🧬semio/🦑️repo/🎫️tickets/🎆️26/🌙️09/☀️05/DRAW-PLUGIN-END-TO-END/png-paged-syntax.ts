import {join,resolve} from 'node:path';
const input=resolve('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated/png-native/decode.rs');
const compiler=process.env.DRAW_VIEWER_RUSTC;if(!compiler)throw Error('missing pinned compiler');
const fmt=join(compiler,'..','rustfmt');const result=Bun.spawnSync([fmt,'--edition','2021','--emit','stdout',input],{stdout:'ignore',stderr:'inherit'});process.exit(result.exitCode??1);
