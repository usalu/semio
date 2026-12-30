import pathlib,sqlite3,subprocess
root=pathlib.Path.cwd();ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
path=root/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/📄️blob-response.rs"
text=path.read_text();line=next(l for l in text.splitlines() if "self.ingress.push(" in l);begin=line.index("cx.consume_work(work);")+len("cx.consume_work(work);");end=line.index("return Ok(None)",begin);expression=line[begin:end]
line2=next(l for l in text.splitlines() if "self.ingress.verify(" in l);b=line2.index("cx.consume_work(work);")+len("cx.consume_work(work);");e=line2.index("return Ok(None)",b);assert line2[b:e]==expression
fixture=root/"🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🧫️fixtures/🧾️receipt/🔣️.tsv"
values=[tuple(map(int,line.split("\t"))) for line in fixture.read_text().splitlines() if line and not line.startswith("#")]
rows=[(fail,copy,capacity) for copy,capacity,_ in values for fail in (False,True)];db=sqlite3.connect(":memory:");checks=[]
for fail,copy,capacity in rows:
 expected=db.execute("select ?1,?2",(copy,capacity)).fetchone();assert expected==(copy,capacity)
 checks.append(f"{{ let mut cx=Context::default();let answer=if {str(fail).lower()} {{Err(ValueError{{copy:{copy},capacity:{capacity}}})}}else{{Ok(Progress{{copy:{copy},capacity:{capacity}}})}};let result=step(&mut cx,answer);assert_eq!(result.is_err(),{str(fail).lower()});assert_eq!((cx.copy,cx.capacity),({copy},{capacity}));assert_eq!(cx.calls,1); }}")
rs="""#[derive(Default)] struct Context{copy:usize,capacity:usize,calls:usize} struct Progress{copy:usize,capacity:usize} struct ValueError{copy:usize,capacity:usize} struct OriginalTurnFailure; impl From<ValueError> for OriginalTurnFailure{fn from(_:ValueError)->Self{Self}} impl OriginalTurnFailure{fn debit_original(e:ValueError,cx:&mut Context)->Self{cx.copy+=e.copy;cx.capacity+=e.capacity;cx.calls+=1;Self}} impl Context{fn consume_retained(&mut self,p:Progress)->Result<(),OriginalTurnFailure>{self.copy+=p.copy;self.capacity+=p.capacity;self.calls+=1;Ok(())}} fn step(cx:&mut Context,answer:Result<Progress,ValueError>)->Result<(),OriginalTurnFailure>{"""+expression+";Ok(())} fn main(){"+"\n".join(checks)+"}"
out=ticket/"🗑️generated/blob-response-debit";out.mkdir(parents=True,exist_ok=True);rustc="/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc,"--edition=2021","-Awarnings","-","-o",str(out/"check")],input=rs,text=True,check=True,timeout=12);subprocess.run([str(out/"check")],check=True,timeout=5);print("push and verify source joins debit each receipt exactly once; StepContext and error types mocked")
