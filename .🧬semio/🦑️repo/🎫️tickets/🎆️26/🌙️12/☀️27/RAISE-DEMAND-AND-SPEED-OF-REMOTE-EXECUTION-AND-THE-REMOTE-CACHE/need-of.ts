/** 📏️ The megabytes a test file books on a worker, by the table of the file budgets. Usage: bun need-of.ts <file> */
const {readTestFileBudgetsV1,testFileNeedMegabytesV1}=await import(process.cwd()+"/🧰️framework/🔨️modules/🏃️process/🧪️testing/👷️workers/📏️file-budgets/🟦️.ts");console.log(testFileNeedMegabytesV1(readTestFileBudgetsV1(),[process.argv[2]!])??0);
