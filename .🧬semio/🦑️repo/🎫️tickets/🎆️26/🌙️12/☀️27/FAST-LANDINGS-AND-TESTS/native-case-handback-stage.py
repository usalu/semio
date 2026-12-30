"""🚪️ Builds `native-door-hands-case-files-back-stage`, after the TypeScript rule: the native front door plans a case only for what an adapter answers and hands every other TypeScript file or unanswered feature back to the TypeScript planner; one vector is read by both. Native code, so it waits for a native landing. Usage: python3 -I native-case-handback-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='native-door-hands-case-files-back-stage';S=H+ID+'/';UNDER=H+'old-reds-fast-landings-stage/tree/'
T='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️test-file/'
DOOR=T+'⌨️command/🥒️case/🦀️.rs';LAWS=T+'⌨️command/🧪️tests/🦀️.rs';SHARED=T+'🧪️tests/🚪️case-handback/'
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def put(path,text):
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
def write(path,swap):
    source=(UNDER if os.path.exists(UNDER+path) else R)+path;raw=open(source,'rb').read();digest=hashlib.sha256(raw).hexdigest();bases[path]=digest;open(S+'base/'+digest,'wb').write(raw);text=raw.decode()
    old,new=swap;assert text.count(old)==1,(path,text.count(old),old);put(path,text.replace(old,new))
def new(path,text):
    assert not os.path.exists(R+path);bases[path]=None;put(path,text)
write(DOOR,('''        let (directory, _) = file.rsplit_once('/')?;
        let source = format!("{directory}/{feature}");
''','''        let (directory, _) = file.rsplit_once('/')?;
        let answered = if member == feature { adapters.iter().any(|adapter| answers(&root.join(directory).join(adapter))) } else { !member.ends_with(".ts") || answers(&root.join(file)) };
        if !answered { return None; }
        let source = format!("{directory}/{feature}");
'''))
door=open(S+'tree/'+DOOR,encoding='utf8').read()
put(DOOR,door.rstrip('\n')+'''

/// 🥒️ Whether a file beside a feature has the entry point its case host loads; a file without one is left to the TypeScript planner.
fn answers(path: &std::path::Path) -> bool {
    let signature = match path.extension().and_then(|extension| extension.to_str()) {
        Some("ts") => "export default defineTestAdapter(",
        Some("rs") => "pub fn adapter()",
        Some("go") => "func Adapter()",
        Some("py") => "def adapter()",
        Some("cs") => "static Semio.Repo.Test.Adapter Create()",
        _ => return false,
    };
    fs::read_to_string(path).is_ok_and(|text| text.lines().any(|line| line.trim_start().starts_with(signature)))
}
''')
M='🧰️framework/🛍️products/🦑️repo/🔨️modules/';B=M+'📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/⚙️setup/🧪️tests/⏳️busy-funding/'
TODOS=M+'📝️todos/🧪️tests/🔍️todo-scanning/'
new(SHARED+'🔣️.json',json.dumps([{"file":TODOS+'🥒️.feature',"native":"planned"},{"file":TODOS+'🦀️.rs',"native":"planned"},{"file":B+'🟦️.ts',"native":"handed-back"},{"file":B+'🥒️.feature',"native":"handed-back"}],ensure_ascii=False,indent=2)+'\n')
new(SHARED+'🟦️.ts','''/** 🚪️ Law shared with the native front door: it plans a case exactly where the TypeScript planner routes one.
 * @see ../../⌨️command/🥒️case/🦀️.rs, ../../🟦️.ts `testFileCaseV1` */
import{expect,test}from"bun:test";
import{existsSync}from"node:fs";
import{dirname,join}from"node:path";
import{readTestFileTablesV1,routeTestFilesEachV1}from"../../🟦️.ts";
import rows from"./🔣️.json"with{type:"json"};

const root=(()=>{let directory=import.meta.dir;while(!existsSync(join(directory,"MODULE.bazel"))&&dirname(directory)!==directory)directory=dirname(directory);return directory;})();

test("the native front door and the TypeScript planner agree on which files are cases",()=>{
 const tables=readTestFileTablesV1(root);
 for(const row of rows)expect(routeTestFilesEachV1(root,[row.file],tables).routes[0]?.mode==="case",row.file).toBe(row.native==="planned");
});
''')
write(LAWS,('''#[test]
fn deleted_operands_remain_checkout_relative_changes() {''','''#[test]
fn the_native_door_plans_a_case_only_for_what_an_adapter_answers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).ancestors()
        .find(|path| path.join("MODULE.bazel").is_file()).unwrap().canonicalize().unwrap();
    let rows: Vec<Value> = serde_json::from_str(include_str!("../../🧪️tests/🚪️case-handback/🔣️.json")).unwrap();
    for row in rows {
        let file = row["file"].as_str().unwrap();
        let args = ["test-file", "--dry-run", "--json", "--", file].map(str::to_owned);
        let planned = match direct_plan(&root, &root, &args, "en", &|| false) {
            Some(Outcome::Output(output)) => serde_json::from_str::<Value>(&output).unwrap()["files"][0]["mode"] == "case",
            _ => false,
        };
        assert_eq!(planned, row["native"] == "planned", "{file}");
    }
}

#[test]
fn deleted_operands_remain_checkout_relative_changes() {'''))
json.dump({"version":1,"id":ID,"lane":"agent","title":"The native front door hands a file beside a feature that no adapter answers back to the TypeScript planner","after":["case-files-without-adapter-run-stage","old-reds-fast-landings-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
