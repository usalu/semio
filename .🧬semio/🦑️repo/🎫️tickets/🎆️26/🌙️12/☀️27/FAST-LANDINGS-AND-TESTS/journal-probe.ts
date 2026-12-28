/** 🩺️ Asks the change journal of this checkout for its cursor a few times and prints the answer and the time, as the landing does before it walks the tree. */
const root=process.cwd(),B=root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";
const {connectChangeJournalV1}=await import(B+"🏡️resident/📜️journal/🟦️.ts");
const journal=connectChangeJournalV1(root,process.env);
for(let n=0;n<3;n++){const at=performance.now(),answer=await journal.cursor();console.log(new Date().toISOString(),Math.round(performance.now()-at)+" ms",JSON.stringify(answer));}
process.exit(0);
