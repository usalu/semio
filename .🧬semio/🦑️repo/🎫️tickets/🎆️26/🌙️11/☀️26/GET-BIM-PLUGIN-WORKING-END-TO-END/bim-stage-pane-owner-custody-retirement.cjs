const fs=require("fs"),assert=require("assert/strict");const p=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/",g=p+"🗑️generated/",base=g+"bim-pane-owner-input-custody-stage/",sha=x=>Bun.SHA256.hash(x,"hex"),r=fs.readFileSync(base+"review.json");assert.equal(sha(r),"800bd5897d8cd44f32503aa2064907b131af44f72e2d15b3fc8a15aad9cdcb1b");const row=JSON.parse(r).changes[0];let s=fs.readFileSync(base+row.after,"utf8");function sub(a,b){assert.equal(s.split(a).length,2,a);s=s.replace(a,b)}
sub("  if let Some(held)=self.held.as_ref(){\n   let exact=","  if cx.is_cancelled()||cx.should_yield()||cx.fuel_remaining()<1{return Ok(OwnedPanePollOffer::Pending)}\n  if let Some(held)=self.held.as_ref(){\n   cx.consume_fuel(1);\n   let exact=");
sub("  Ok(OwnedPanePollOffer::Accepted)\n }\n}\n\nimpl PluginExchangeOutput{",`  Ok(OwnedPanePollOffer::Accepted)
 }
 fn discard(&mut self,owner:semio_plugin_reactor_lifecycle::instance_lifetime::NativeCloseKey,cx:&mut semio_framework_job::StepContext<'_>)->Result<bool,semio_framework_job::OriginalTurnFailure>{
  let Some(held)=self.held.as_ref()else{return Ok(true)};
  if held.owner!=owner{return Ok(false)}
  let progress=semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:std::mem::size_of::<OwnedPanePollFact>(),..Default::default()};
  if cx.retirement_should_yield()||cx.fuel_remaining()<1||!progress.fits(cx.retained_grant()){return Ok(false)}
  cx.consume_retained(progress)?;cx.consume_fuel(1);self.held=None;Ok(true)
 }
}

impl PluginExchangeOutput{`);
const out=g+"bim-pane-owner-custody-retirement-stage/";fs.mkdirSync(out,{recursive:true});let after=sha(s);fs.writeFileSync(out+after,s);let result=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:[{path:row.path,before:row.after,after,source:"object",stage:"host"}],nativePin:"94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01"},null,2)+"\n";fs.writeFileSync(out+"review.json",result);console.log(JSON.stringify({pin:sha(result),after}));