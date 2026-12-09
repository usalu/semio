const t=new Bun.Transpiler({loader:"ts"});t.transformSync(await Bun.file(process.argv[2]).text());console.log("syntax ok");
