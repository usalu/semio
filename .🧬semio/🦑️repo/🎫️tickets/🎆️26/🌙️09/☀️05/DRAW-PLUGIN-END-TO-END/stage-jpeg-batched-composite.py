from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
base=(ticket/"image-original-jpeg-paged.guarded.patch").read_text()
import re
source=(ticket/"draw-reserved-image-candidate.rs").read_text()
needle="   self.decoder.begin_close();self.jpeg.begin_close();if !self.decoder.terminal_is_empty(){cx.with_original_retirement(|cx|self.decoder.close(cx))?;return Ok(None);}if !self.jpeg.terminal_is_empty(){cx.with_original_retirement(|cx|self.jpeg.close(cx))?;return Ok(None);}"
replacement="""   self.decoder.begin_close();self.jpeg.begin_close();
   while !cx.retirement_should_yield()&&(!self.decoder.terminal_is_empty()||!self.jpeg.terminal_is_empty()){
    let before=cx.retained_progress();let fuel=cx.fuel_remaining();
    if !self.decoder.terminal_is_empty(){cx.with_original_retirement(|cx|self.decoder.close(cx))?;}else{cx.with_original_retirement(|cx|self.jpeg.close(cx))?;}
    if before==cx.retained_progress()&&fuel==cx.fuel_remaining(){break}
   }
   if !self.decoder.terminal_is_empty()||!self.jpeg.terminal_is_empty(){return Ok(None);}"""
assert source.count(needle)==1
next_source=source.replace(needle,replacement)
pattern=r"(?m)^--- /dev/null\n\+\+\+ b/[^\n]*🎟️reserved-image\.rs\n@@ -0,0 \+1,\d+ @@\n(?:\+[^\n]*\n)*"
matches=list(re.finditer(pattern,base));assert len(matches)==1
match=matches[0];lines=match.group().splitlines(keepends=True)
assert "".join(line[1:] for line in lines[3:])==source
new_lines=next_source.splitlines(keepends=True)
replacement_patch="".join(lines[:2])+f"@@ -0,0 +1,{len(new_lines)} @@\n"+"".join("+"+line for line in new_lines)
result=base[:match.start()]+replacement_patch+base[match.end():]
assert result.count("\n+++ b/")==19
(ticket/"image-original-jpeg-batched.guarded.patch").write_text(result)
generated=ticket/"🗑️generated"/"jpeg-paged"
(generated/"reserved-batched.rs").write_text(next_source)
body=replacement.replace("self.decoder","decoder").replace("self.jpeg","jpeg").replace("return Ok(None);","return Ok(());")
root="""use semio_framework_job::{StepContext,OriginalTurnFailure,InteractiveJobCloseStep};
trait Work{
 fn begin_close(&mut self);
 fn terminal_is_empty(&self)->bool;
 fn close(&mut self,cx:&mut StepContext<'_>)->Result<InteractiveJobCloseStep,OriginalTurnFailure>;
}
fn checked(decoder:&mut impl Work,jpeg:&mut impl Work,cx:&mut StepContext<'_>)->Result<(),OriginalTurnFailure>{
"""+body+"""
 Ok(())
}
"""
(generated/"retirement-batch-fragment.rs").write_text(root)
print("guarded 19-file reserved work anchor matches")
