from pathlib import Path
import difflib,hashlib,json,re
root=Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity");ticket=Path(__file__).parent
w=json.loads((ticket/"native-observation-generation-witness.json").read_text());patch=(ticket/"native-observation-generation.patch").read_text();assert hashlib.sha256(patch.encode()).hexdigest()==w["patchSha256"]; lines=patch.splitlines(keepends=True);i=0;native={}
while i<len(lines):
 assert lines[i].startswith("--- a/");name=lines[i][6:].rstrip("\n");original=Path(name).read_text();assert hashlib.sha256(original.encode()).hexdigest()==w[name]["before"];old=original.splitlines(keepends=True);i+=2;new=[];pos=0
 while i<len(lines) and lines[i].startswith("@@ "):
  m=re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@",lines[i]);assert m;at=int(m.group(1))-1;new+=old[pos:at];pos=at;i+=1
  while i<len(lines) and not lines[i].startswith("--- ") and lines[i][:1] in (" ","+","-"):
   k,v=lines[i][0],lines[i][1:]
   if k in (" ","-"):assert old[pos]==v;pos+=1
   if k in (" ","+"):new.append(v)
   i+=1
 new+=old[pos:];text="".join(new);assert hashlib.sha256(text.encode()).hexdigest()==w[name]["after"];native[name]=text
files={}
def append(rel,addition,post=False):
 path=str(root/rel);base=native[path] if post else Path(path).read_text();files[path]=[base,base+addition]
append("🎫️gate/📜️receipt/🧪️tests/🦀️.rs",'''

#[test]
fn observation_failure_and_publication_failure_invalidate_receipt_evidence() {
    let scratch=Scratch::new("observation-fence");
    let root=scratch.0.join("gate");
    LedgerTransaction::initialize(&root).unwrap();
    let at=wall().unwrap();
    let sample=HolderSample{pid:u64::from(std::process::id()),start_ms:140000,boot_at_ms:90000,now_ms:at,observed_megabytes:Some(32)};
    let (waiter,grant)=wires(sample.pid,sample.start_ms,sample.boot_at_ms,at);
    let receipt=issue(&root,&waiter,&grant);
    let row=||acquire(&root).read_grant(receipt.id()).unwrap().unwrap();
    let stats=root.join("grants/held-1234.stats");
    assert!(receipt.check(&timing(),&|_|Some(sample),true,1,&||false).unwrap().is_some());
    let first=row();let first_stats:Value=serde_json::from_slice(&fs::read(&stats).unwrap()).unwrap();
    assert_eq!(first["observedMegabytes"],32);assert_eq!(first["observationId"],first_stats["observationId"]);
    let absent=HolderSample{observed_megabytes:None,..sample};
    assert!(receipt.check(&timing(),&|_|Some(absent),true,1,&||false).unwrap().is_some());
    let failed=row();assert!(failed["observedMegabytes"].is_null());assert_eq!(failed["observationUncertain"],true);assert!(failed.get("observationId").is_none());
    assert_eq!(serde_json::from_slice::<Value>(&fs::read(&stats).unwrap()).unwrap(),first_stats);
    assert!(receipt.check(&timing(),&|_|Some(sample),true,1,&||false).unwrap().is_some());
    fs::remove_file(&stats).unwrap();fs::create_dir(&stats).unwrap();
    assert!(receipt.check(&timing(),&|_|Some(sample),true,1,&||false).unwrap().is_some());
    let publication_failed=row();assert!(publication_failed["observedMegabytes"].is_null());assert_eq!(publication_failed["observationUncertain"],true);assert!(publication_failed.get("observationId").is_none());
    fs::remove_dir(&stats).unwrap();
    let wrong=HolderSample{start_ms:sample.start_ms+1,..sample};
    assert!(receipt.check(&timing(),&|_|Some(wrong),true,1,&||false).is_err());
    assert!(row()["observedMegabytes"].is_null());
    assert!(receipt.retire(&timing()).unwrap());
}
''')
append("📏️decision/💳️charge/🧪️tests/🦀️.rs",'''

#[test]
fn uncertain_observation_keeps_the_whole_booking_across_shortcuts() {
    let memory=json!({"rampMilliseconds":60000,"rampLookaheadMilliseconds":1,
        "unobserved":{"afterMilliseconds":1,"keepMegabytes":0,"keepBasisPoints":0}});
    for (operation,retained,age) in [("command",true,10000000.),("command",false,1.),("graph-plan",true,10000000.)] {
        let grant=json!({"operation":operation,"retainReservation":retained,"reservedMegabytes":4000,
            "observedMegabytes":null,"observationUncertain":true,"admittedAtMs":10000});
        let now=10000.+age;
        assert_eq!(committed_megabytes(&memory,16000.,&grant,now),4000.,"{operation} {retained}");
        assert_eq!(unrealized_megabytes(&memory,16000.,&grant,0.,now),4000.,"{operation} {retained}");
    }
}
''')
append("🎫️gate/📖️status/🦀️.rs",'''

#[cfg(test)]
mod observation_fence_tests {
    use super::*;
    use std::time::{SystemTime,UNIX_EPOCH};

    #[test]
    fn current_reader_fences_shared_vectors_and_tree_ownership() {
        let fixture:Value=serde_json::from_str(include_str!("../../🧪️tests/observation-fence.json")).unwrap();
        let at=SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as u64;
        let pid=u64::from(std::process::id());
        let start=session_store::usage::process_start(pid).unwrap();
        let root=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
            .join(format!("observation-status-{pid}"));
        fs::create_dir_all(root.join("grants")).unwrap();
        fs::write(root.join(text(protocol(),"bootFile")),serde_json::to_vec(&json!({"bootAtMs":1,"uptimeMs":0})).unwrap()).unwrap();
        fs::write(root.join("grants/vector0001.format"),serde_json::to_vec(&json!({"format":integer(protocol(),"grantFormat")})).unwrap()).unwrap();
        let policy=json!({"wait":{"staleMilliseconds":fixture["maximumAge"],"heartbeatMilliseconds":10000}});
        for case in fixture["cases"].as_array().unwrap() {
            let offset=fixture["now"].as_u64().unwrap() as i64-case["at"].as_i64().unwrap();
            let observed_at=if offset>=0 {at-offset as u64} else {at+(-offset) as u64};
            let mut row=json!({"id":"vector0001","operation":"command","jobs":1,"cpu":1,"reservedMegabytes":4000,
                "admittedAtMs":at,"observedMegabytes":case["value"],"pid":pid,"startMs":start,"bootAtMs":1,"observationAtMs":observed_at});
            if !case["mainId"].is_null(){row["observationId"]=case["mainId"].clone();}
            let mut stats=json!({"peakMegabytes":128,"observations":1,"deviationMegabytes":0});
            if !case["statsId"].is_null(){stats["observationId"]=case["statsId"].clone();}
            fs::write(root.join("grants/vector0001.json"),serde_json::to_vec(&row).unwrap()).unwrap();
            fs::write(root.join("grants/vector0001.stats"),serde_json::to_vec(&stats).unwrap()).unwrap();
            let actual=grants(&root,&policy,at,&mut HashMap::new(),&||false).unwrap();
            assert_eq!(actual.len(),1,"{}",case["name"]);
            assert_eq!(actual[0]["observedMegabytes"],case["expected"],"{}",case["name"]);
            assert_eq!(actual[0]["observationUncertain"]==true,case["expected"].is_null(),"{}",case["name"]);
        }
        let mut row=json!({"id":"vector0001","operation":"command","jobs":1,"cpu":1,"reservedMegabytes":4000,
            "admittedAtMs":at,"observedMegabytes":128,"pid":pid,"startMs":start,"bootAtMs":1,"observationAtMs":at,"observationId":"sample0001"});
        let mut stats=json!({"observationId":"sample0001","peakMegabytes":128,"observations":1,"deviationMegabytes":0,
            "observedTree":{"pid":pid,"startMs":start,"bootAtMs":1,"megabytes":128,"scope":"a".repeat(64)}});
        for mutation in ["valid","owner","value"] {
            if mutation=="owner" {stats["observedTree"]["pid"]=(pid+1).into();}
            if mutation=="value" {stats["observedTree"]["pid"]=pid.into();stats["observedTree"]["megabytes"]=127.into();}
            fs::write(root.join("grants/vector0001.json"),serde_json::to_vec(&row).unwrap()).unwrap();
            fs::write(root.join("grants/vector0001.stats"),serde_json::to_vec(&stats).unwrap()).unwrap();
            let actual=grants(&root,&policy,at,&mut HashMap::new(),&||false).unwrap();
            assert_eq!(actual[0]["observedMegabytes"].is_null(),mutation!="valid","{mutation}");
        }
        row["observationUncertain"]=true.into();
        fs::write(root.join("grants/vector0001.json"),serde_json::to_vec(&row).unwrap()).unwrap();
        let actual=grants(&root,&policy,at,&mut HashMap::new(),&||false).unwrap();
        assert!(actual[0]["observedMegabytes"].is_null());
        row.as_object_mut().unwrap().remove("observationUncertain");
        row["startMs"]=start.saturating_add(86_400_000).into();
        fs::write(root.join("grants/vector0001.json"),serde_json::to_vec(&row).unwrap()).unwrap();
        let wrong_birth=grants(&root,&policy,at,&mut HashMap::new(),&||false).unwrap();
        assert!(wrong_birth.is_empty(),"a current PID with a predecessor birth is not a live owner");
        fs::remove_dir_all(root).unwrap();
    }
}
''',True)
fixture_path=str(root/"🧪️tests/observation-fence.json");assert not Path(fixture_path).exists();files[fixture_path]=["",(ticket/"ts-observation-generation-fixture.json").read_text()]
patch="".join("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile=("/dev/null" if not a else "a/"+p),tofile="b/"+p)) for p,(a,b) in files.items())
witness={p:{"before":None if not a else hashlib.sha256(a.encode()).hexdigest(),"after":hashlib.sha256(b.encode()).hexdigest()} for p,(a,b) in files.items()};witness["requiresNativePatchSha256"]=w["patchSha256"];witness["patchSha256"]=hashlib.sha256(patch.encode()).hexdigest();(ticket/"native-observation-tests.patch").write_text(patch);(ticket/"native-observation-tests-witness.json").write_text(json.dumps(witness,indent=2)+"\n");print(json.dumps(witness,indent=2))
