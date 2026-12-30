const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{spawnSync}=require("node:child_process"),{DatabaseSync}=require("node:sqlite");
const root=__dirname, source=f.readFileSync(p.join(process.argv[2],"../🫧️transient/🧵️work/🦀️.rs"),"utf8");
const arm=source.match(/                ViewIntent::ShowComparison\(text\)([\s\S]+?)\n                ViewIntent::GoToChange/)[0].split("\n                ViewIntent::GoToChange")[0];
const cases=JSON.parse(f.readFileSync(p.join(root,"compare-report-redelivery-cases.json")));
const db=new DatabaseSync(":memory:");const oracle=db.prepare("select ? = '' or (? = 'current' and ? <> '?' and ? is not ?) as accepted");
const lit=x=>JSON.stringify(x), opt=x=>x===null?"None":"Some("+lit(x)+")";
for(const row of cases)a.equal(Boolean(oracle.get(row.offered,row.source,row.offered,row.offered,row.held).accepted),row.expect,row.name);db.close();
const extracted=arm.replaceAll("ViewIntent::ShowComparison","Intent::ShowComparison").replaceAll("return forwarded(Vec::new())","return false");
const runtime=[
"struct Report<'a>(&'a str); impl<'a> Report<'a>{fn action_token(&self)->Option<&'a str>{Some(self.0)}}",
"struct View<'a>{comparison:&'a str} enum Intent<'a>{ShowComparison(&'a str)}",
"fn current_comparison<'a>(s:&'a str,live:bool)->Option<Report<'a>>{(live&&s != \"?\"&&!s.is_empty()).then_some(Report(s))}",
"fn receives(offered:&str,held:Option<&str>,index_source:bool)->bool{let current=View{comparison:held.unwrap_or(\"\")};let intent=Intent::ShowComparison(offered);match intent{"+extracted.trimEnd().replace(/,$/,"")+", _ => {}} true}",
"fn main(){",...cases.map(row=>"assert_eq!(receives("+lit(row.offered)+","+opt(row.held)+","+(row.source==="current")+"),"+row.expect+","+lit(row.name)+");"),"}"].join("\n");
const src=p.join(root,"🗑️generated","compare-report-redelivery.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,runtime);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
console.log(cases.length,"mounted Compare report admissions matched SQLite");
