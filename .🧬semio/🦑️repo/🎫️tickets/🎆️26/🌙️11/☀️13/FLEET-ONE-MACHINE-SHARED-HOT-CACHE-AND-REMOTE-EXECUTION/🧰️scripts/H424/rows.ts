export const makeRows=(size:number,hugeEvery=3,hugeRepeat=1100)=>{
const base="/work/semio",bun=`${base}/.cache/b/t/m/bun/0123abcd/bun`;
const rows:any[]=[];let pid=100;
const add=(parent:number,command:string,kb:number,state=false)=>{rows.push({pid:++pid,parent,group:parent,memoryKilobytes:kb,stopped:state,elapsedSeconds:30+pid%500,cpuSeconds:pid%97,start:`Mon Dec  1 04:${String(pid%60).padStart(2,"0")}:00 2026`,command});return pid;};
add(0,"/sbin/launchd",9000);
for(let i=0;i<30;i++){
 const big=`${bun} -e ${"🧰️framework/🔨️modules/ ".repeat(hugeRepeat)}`;
 const top=add(1,i%hugeEvery===0?big:`${bun} ${base}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/script.ts repo run project${i}:test`,180000+i*1000);
 for(let j=0;j<6;j++)add(top,j%2?`rustc --crate-name c${i}x${j} --edition 2021 ${base}/src/lib.rs`:`${bun} ${base}/node_modules/typescript/bin/tsc -p ${base}/p${i}/tsconfig.json`,90000);
}
while(rows.length<size)add(1,`/usr/libexec/daemon${rows.length} --flag ${"x".repeat(60)}`,2000+rows.length%5000);
return rows;};
