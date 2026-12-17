const [file, mode]=process.argv.slice(2);
const before=await Bun.file(file).text();
const old='let progress=result.map_err(|error|Fault::from(error.domain_message()))?;if !progress.done{if before == (cx.fuel_remaining(), cx.retained_progress()) {cx.note_silent_gate(progress.phase, None);}return Ok(false);}let(close,plan)=self.vector.take()';
const after='let progress=result.map_err(|error|Fault::from(error.domain_message()))?;if !progress.done{if before == (cx.fuel_remaining(), cx.retained_progress()) {cx.note_silent_gate(progress.phase, None);return Ok(false);}continue;}let(close,plan)=self.vector.take()';
if(before.split(old).length!==2)throw Error('owned vector progress boundary changed');
const next=before.replace(old,after);
if(mode==='apply'){if(await Bun.file(file).text()!==before)throw Error('owned export changed');await Bun.write(file,next);}
else console.log(new Bun.CryptoHasher('sha256').update(before).digest('hex'),new Bun.CryptoHasher('sha256').update(next).digest('hex'));