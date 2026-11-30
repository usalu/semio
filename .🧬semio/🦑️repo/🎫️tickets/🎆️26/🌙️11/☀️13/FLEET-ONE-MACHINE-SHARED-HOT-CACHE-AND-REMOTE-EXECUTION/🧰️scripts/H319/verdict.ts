const m=await import(process.cwd()+"/🧰️framework/🔨️modules/🏃️process/🧪️testing/🗂️suites/🖥️platforms/🟦️.ts");
console.log(JSON.stringify(m.processPlatformVerdictV1(["permission-bits","python3-command"],false)),JSON.stringify(m.processPlatformVerdictV1(["python3-command","permission-bits"],false)));
