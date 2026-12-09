import adapter from "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🟦️.ts";
for(const [name,s] of Object.entries((adapter as any).scenarios)){try{await (s as any).subject();console.log("PASS",name);}catch(e){console.log("FAIL",name,String((e as Error).message).slice(0,1500));}}
