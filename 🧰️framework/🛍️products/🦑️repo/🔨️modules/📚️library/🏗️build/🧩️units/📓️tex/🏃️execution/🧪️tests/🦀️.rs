//! 🧪️ Checks the TeX action against the shared auxiliary and document vectors.

use super::{artifact,digest,execute,normalize_aux,recognized,words,CANCELLED};
use serde_json::{json,Value};
use std::fs;
use std::path::Path;

#[test]
fn tex_action_isolates_aux_and_preserves_receipt_digests(){
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in fixture["aux"].as_array().unwrap(){
        assert_eq!(normalize_aux(row["text"].as_str().unwrap(),&||false).unwrap(),row["expected"]);
    }
    let text=fixture["aux"][0]["expected"].as_str().unwrap();
    let dependency=artifact("tex:notes/base",text,&||false).unwrap();
    assert!(artifact("tex:../base",text,&||false).is_err());
    assert!(artifact("tex:notes/base",fixture["aux"][0]["text"].as_str().unwrap(),&||false).is_err());
    assert!(artifact("tex:notes/empty","",&||false).is_ok());
    let mut argv=words("notes/ref.tex","{out}");
    argv.insert(0,"tectonic".into());
    let unit=json!({"id":"tex:notes/ref","language":"tex","kind":"document","sources":["notes/ref.tex"],"outputs":["ref.pdf"],
        "interface":{"kind":"tex-aux"},"dependencies":[{"unit":"tex:notes/base","use":"interface"}],
        "toolchain":{"id":"Tectonic 0.16.9","parts":[]},"action":{"argv":argv,"env":{"SOURCE_DATE_EPOCH":"0","FORCE_SOURCE_DATE":"1","SEMIO_TEX_STEM":"ref"}}});
    assert!(recognized(&unit));
    let sources=std::collections::BTreeMap::from([("notes/ref.tex",fixture["files"]["notes/ref.tex"].as_str().unwrap().as_bytes())]);
    let runner=|cwd:&Path,args:&[String],version:&str| {
        assert_eq!(version,"Tectonic 0.16.9");
        assert_eq!(&args[..4],["-X","compile","notes/ref.tex","--outdir"]);
        assert_eq!(fs::read_to_string(cwd.join("notes/base.aux")).unwrap(),text);
        assert_eq!(fs::read(cwd.join("notes/ref.tex")).unwrap(),sources["notes/ref.tex"]);
        assert!(!cwd.join("notes/base.tex").exists());
        let out=Path::new(&args[4]);
        fs::write(out.join("ref.aux"),fixture["aux"][0]["text"].as_str().unwrap()).unwrap();
        fs::write(out.join("ref.pdf"),b"%PDF fixture").unwrap();
        fs::write(out.join("ref.bbl"),b"bibliography").unwrap();
        Ok((true,String::new()))
    };
    let receipt=execute(&unit,&sources,&[dependency.clone()],&runner,&||false).unwrap();
    assert!(receipt.success);
    assert_eq!(receipt.outputs,digest(format!("{}\n{}",digest(b"bibliography"),digest(b"%PDF fixture")).as_bytes()));
    assert_eq!(receipt.interface.unwrap(),digest(format!("polyglot-tex-aux-v1\n{text}").as_bytes()));
    assert_eq!(receipt.artifact.as_deref(),Some(text));
    let cancelled=execute(&unit,&sources,&[dependency],&|_,_,_|panic!("cancelled action reached compiler"),&||true);
    assert!(matches!(cancelled,Err(CANCELLED)));
}

#[test]
fn tex_run_cuts_off_body_edits_and_rechecks_auxiliary_receipts(){
    use crate::{engine::{run,RunMode,RunOptions},Scratch};
    use std::sync::atomic::{AtomicUsize,Ordering};
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let scratch=Scratch::new().unwrap();
    let files=fixture["files"].as_object().unwrap();
    fs::create_dir(scratch.0.join("notes")).unwrap();
    for(name,text)in files{fs::write(scratch.0.join(name),text.as_str().unwrap()).unwrap();}
    fs::write(scratch.0.join("notes/base.aux"),"workspace sentinel").unwrap();
    let calls=AtomicUsize::new(0);
    let compiler=|cwd:&Path,args:&[String],_:&str|{
        calls.fetch_add(1,Ordering::Relaxed);
        let source=fs::read_to_string(cwd.join(&args[2])).unwrap();
        let stem=Path::new(&args[2]).file_stem().unwrap().to_str().unwrap();
        let aux=if stem=="base"{
            if source.contains("Updated heading"){r"\newlabel{base}{{2}{1}}"}else{r"\newlabel{base}{{1}{1}}"}
        }else{
            let base=fs::read_to_string(cwd.join("notes/base.aux")).unwrap();
            assert!(base.starts_with(r"\newlabel{base}"),"Unexpected producer auxiliary {base:?} for {stem}");
            assert!(!cwd.join("notes/base.tex").exists());
            ""
        };
        let out=Path::new(&args[4]);
        fs::write(out.join(format!("{stem}.aux")),aux).unwrap();
        fs::write(out.join(format!("{stem}.pdf")),source).unwrap();
        Ok((true,String::new()))
    };
    let run=|stop:&(dyn Fn()->bool+Sync)|{
        let options=RunOptions{only:vec!["tex:notes/ref"],receipts:Some("receipts"),file:Some("report.json"),json:true,concurrency:2};
        run(&scratch.0,&scratch.0,files.keys().cloned().collect(),options,RunMode::Tex{toolchain:"Tectonic 0.16.9",runner:&compiler},"en",stop,&mut |_|{})
    };
    let mut keys=Vec::new();
    for case in fixture["runCases"].as_array().unwrap(){
        if let Some(edit)=case["edit"].as_array(){
            let name=scratch.0.join("notes/base.tex");
            let prior=fs::read_to_string(&name).unwrap();
            fs::write(name,prior.replace(edit[0].as_str().unwrap(),edit[1].as_str().unwrap())).unwrap();
        }
        let count=calls.load(Ordering::Relaxed);
        let output=run(&||false).unwrap();
        assert_eq!(fs::read_to_string(scratch.0.join("report.json")).unwrap(),output.text);
        let rows:Value=serde_json::from_str(&output.text).unwrap();
        let changed=case["changed"].as_array().unwrap();
        let ran=changed.iter().filter(|row|**row==true).count();
        assert_eq!(rows["ran"],ran);
        assert_eq!(rows["hit"],changed.len()-ran);
        assert_eq!(calls.load(Ordering::Relaxed)-count,ran);
        assert_eq!(rows["cutoff"],case["cutoff"]);
        let next=rows["units"].as_array().unwrap().iter().map(|unit|unit["key"].clone()).collect::<Vec<_>>();
        assert_eq!(rows["units"].as_array().unwrap().iter().map(|unit|unit["id"].clone()).collect::<Vec<_>>(),*fixture["documents"].as_array().unwrap());
        for((left,right),expected)in keys.iter().zip(&next).zip(changed){assert_eq!(json!(left!=right),*expected);}
        keys=next;
    }
    let key=keys[0].as_str().unwrap();
    let receipt=scratch.0.join("receipts/receipts").join(&key[..2]).join(format!("{key}.json"));
    let mut invalid:Value=serde_json::from_slice(&fs::read(&receipt).unwrap()).unwrap();
    invalid["artifact"]=json!(r"\newlabel{another}{{1}{1}}");
    fs::write(receipt,invalid.to_string()).unwrap();
    let repaired:Value=serde_json::from_str(&run(&||false).unwrap().text).unwrap();
    assert_eq!(repaired["ran"],1);
    assert_eq!(repaired["hit"],1);
    assert_eq!(fs::read_to_string(scratch.0.join("notes/base.aux")).unwrap(),"workspace sentinel");
    assert!(matches!(run(&||true),Err(CANCELLED)));
}

#[test]
fn tex_plans_transitive_local_package_sources(){
    use semio_framework_repo_library_build_unit_planner::{plan,Source};
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let fixture=&fixture["packageClosure"];
    let result=plan(fixture["files"].as_object().unwrap().keys().cloned().collect(),Source::Tex("Tectonic 0.16.9"),
        |name|Ok(fixture["files"][name].as_str().unwrap().to_owned()),4194304,128,&||false).unwrap();
    assert_eq!(result.units,1);
    assert_eq!(result.graph["units"][0]["inputs"],fixture["inputs"]);
}
