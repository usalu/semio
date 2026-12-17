const S='🎓️teaching/🏛️architecture/🧍️staffage'
const {findingsOfText}=await import(process.cwd()+'/'+S+'/🎯️targets/⚛️react/🌐️vite/🩺️findings/🧵️worker/🟦️.ts')
for (const slug of process.argv.slice(2)){
const file=Array.from(new Bun.Glob(S+'/🗂️catalog/*/*'+slug+'/🔣️.json').scanSync())[0]
const issues=findingsOfText(await Bun.file(file).text())
console.log(slug,issues.length)
await Bun.write(import.meta.dir+'/🗑️generated/'+slug+'.json', JSON.stringify(issues))
}
