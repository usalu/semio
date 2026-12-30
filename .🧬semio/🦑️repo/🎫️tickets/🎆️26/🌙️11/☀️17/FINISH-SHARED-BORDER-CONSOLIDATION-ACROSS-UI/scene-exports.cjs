const fs = require('node:fs')
const assert = require('node:assert/strict')
const sharp = require('sharp')
const {spawnSync} = require('node:child_process')
const fixture = JSON.parse(fs.readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🧫️fixtures/scene-style.json",'utf8'))
const reports = process.argv[2] ? fs.readFileSync(process.argv[2],'utf8').split('\n').filter(l=>l.startsWith('GOLDEN ')).map(l=>JSON.parse(l.slice(7))) : fixture.cases
async function verify(){
 assert.equal(reports.length, fixture.cases.length)
 for(const row of fixture.cases) {
  const {name,svg,pdf} = reports.find(s=>s.name===row.name)
  const metadata=await sharp(Buffer.from(svg)).metadata()
  assert.equal(metadata.format,'svg')
  assert(metadata.width>0 && metadata.height>0, name)
  const info=spawnSync('pdfinfo',['-'],{input:pdf,encoding:'utf8'})
  assert.equal(info.status,0, name+' '+info.stderr)
  assert.match(info.stdout,/Pages:\s+1\s/)
  assert.match(info.stdout,/Page size:\s+[1-9][0-9.]* x [1-9][0-9.]* pts/)
  const pixels=await sharp(Buffer.from(svg)).ensureAlpha().raw().toBuffer()
  if(name!=='disjoint-clips-hide'&&name!=='text-with-gradient-and-clip') assert(pixels.some((v,i)=>i%4===3&&v>0), name)
  console.log(name,metadata.width,metadata.height,info.stdout.match(/Page size:\s+(.+)/)[1])
 }
}
verify().catch(e=>{console.error(e);process.exitCode=1})
