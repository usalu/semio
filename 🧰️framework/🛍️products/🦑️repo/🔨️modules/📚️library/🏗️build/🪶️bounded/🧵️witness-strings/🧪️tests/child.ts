import{processWitnessStringsV1}from"../🟨️.mjs";
const texts=JSON.parse(process.argv[2]!) as string[],table=processWitnessStringsV1(),ids=texts.map(text=>table.intern(text));
table.flush();process.stdout.write(JSON.stringify({pid:process.pid,ids,size:table.size})+"\n");
process.stdin.on("data",()=>process.stdout.write(JSON.stringify(ids.map(id=>table.at(id)))+"\n"));
process.stdin.resume();
