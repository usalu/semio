from pathlib import Path
from difflib import unified_diff
ticket=Path(__file__).parent
p=ticket/"draw-reserved-image-candidate.rs"
old=p.read_text()
needle="   self.decoder.begin_close();self.jpeg.begin_close();if !self.decoder.terminal_is_empty(){cx.with_original_retirement(|cx|self.decoder.close(cx))?;return Ok(None);}if !self.jpeg.terminal_is_empty(){cx.with_original_retirement(|cx|self.jpeg.close(cx))?;return Ok(None);}"
replacement="""   self.decoder.begin_close();self.jpeg.begin_close();
   while !cx.retirement_should_yield()&&(!self.decoder.terminal_is_empty()||!self.jpeg.terminal_is_empty()){
    let before=cx.retained_progress();let fuel=cx.fuel_remaining();
    if !self.decoder.terminal_is_empty(){cx.with_original_retirement(|cx|self.decoder.close(cx))?;}else{cx.with_original_retirement(|cx|self.jpeg.close(cx))?;}
    if before==cx.retained_progress()&&fuel==cx.fuel_remaining(){break}
   }
   if !self.decoder.terminal_is_empty()||!self.jpeg.terminal_is_empty(){return Ok(None);}
"""
assert old.count(needle)==1
new=old.replace(needle,replacement.rstrip("\n"))
(ticket/"image-prepublication-batch.patch").write_text("".join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile="a/draw-reserved-image-candidate.rs",tofile="b/draw-reserved-image-candidate.rs")))
print("staged prepublication retirement batch")
