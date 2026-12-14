const files=(await Bun.stdin.text()).split("\0").filter(Boolean);let bad=0;
for(const file of files){try{const text=await Bun.file(file).text();Bun.TOML.parse(text);}catch(error){bad++;console.log(file,String(error).slice(0,200));}}
console.log(`parsed ${files.length} manifests, ${bad} bad`);
