const m=await import("/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts");
const since=Number(process.argv[2]);const rows=m.killJournalV1().filter(r=>r.at>=since&&/slice-worker/.test(r.reason));
console.log(JSON.stringify({stop:rows.filter(r=>r.signal==="SIGSTOP").length,kill:rows.filter(r=>r.signal==="SIGKILL").length}));
