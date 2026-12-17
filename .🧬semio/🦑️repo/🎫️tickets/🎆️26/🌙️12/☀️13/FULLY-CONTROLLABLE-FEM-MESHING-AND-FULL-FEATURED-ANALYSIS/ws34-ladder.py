import re
p="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧵️session/🎞️visual-job/🪜️solve-step/🥦️close-ladder/🦀️.rs"
s=open(p,encoding='utf-8').read()
s=s.replace("self.close_lane > 22","self.close_lane > 19")
for line in ["            && self.modal_build.is_none()\n","            && self.ldlt.is_none()\n","            && self.modal_mass.is_none()\n"]:
    assert line in s; s=s.replace(line,"")
s=s.replace("                self.envelope = semio_s_fem_sparse::EnvelopeScan::new();\n","")
s=s.replace("matches!(self.close_lane, 0 | 2 | 4 | 5 | 7 | 8)","matches!(self.close_lane, 0 | 2 | 4 | 5)")
# lane 6
a=s.index("            6 => {\n                let Some(job) = self.modal_build.as_mut()")
b=s.index("            10 => {\n                let Some(domain)")
lane6='''            6 => {
                let Some(job) = self.subspace.as_mut() else {
                    self.close_lane += 1;
                    return Ok(Self::close_rung((false, 1, 0)));
                };
                let step = job.close_step(maximum_bytes);
                if step.0 {
                    self.subspace = None;
                }
                step
            }
'''
s=s[:a]+lane6+s[b:]
# remove close_lane_7 and 8 fns
a=s.index("    /// 🧱️ Closes lane 7 of the close ladder.")
b=s.index("    /// 🔩️ Closes lane 11 of the close ladder.")
s=s[:a]+s[b:]
def lane(m):
    n=int(m.group(2)); return m.group(1)+str(n-3 if n>=10 else n)+m.group(3)
s=re.sub(r"^(\s+)(\d+)( =>)",lane,s,flags=re.M)
s=re.sub(r"(close_lane_)(\d+)",lambda m:m.group(1)+str(int(m.group(2))-3 if int(m.group(2))>=10 else int(m.group(2))),s)
s=re.sub(r"(Closes lane )(\d+)",lambda m:m.group(1)+str(int(m.group(2))-3 if int(m.group(2))>=10 else int(m.group(2))),s)
open(p,'w',encoding='utf-8').write(s)
