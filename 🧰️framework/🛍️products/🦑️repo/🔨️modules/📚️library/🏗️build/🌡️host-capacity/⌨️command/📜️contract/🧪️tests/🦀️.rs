use super::*;
    use std::fs;

    fn cases()->Value{serde_json::from_str(include_str!("contract.json")).unwrap()}

    #[test]
    fn policy_values_are_free_but_its_shape_is_not(){
        for row in cases()["policy"].as_array().unwrap(){
            assert_eq!(conforms(&row["compiled"],&row["checkout"]),row["conforms"].as_bool().unwrap(),"{}",row["name"]);
        }
    }

    fn reworded(value:&mut Value){
        match value {
            Value::Object(fields)=>fields.iter_mut().for_each(|(key,child)|{
                if matches!(key.as_str(),"description"|"title"|"$comment") && child.is_string() {*child=Value::from("reworded");} else {reworded(child);}
            }),
            Value::Array(items)=>items.iter_mut().for_each(reworded),
            _=>{}
        }
    }

    #[test]
    fn schema_ignores_prose_and_refuses_contract_edits(){
        let schema=(*host_capacity::SCHEMA).clone();
        assert!(schema_holds(&schema));
        let mut prose=schema.clone();
        reworded(&mut prose["definitions"]["Grant"]);
        reworded(&mut prose["definitions"]["Policy"]);
        prose["title"]=Value::from("reworded");
        prose["definitions"]["Messages"]["const"]["en"]["waiting"]=Value::from("reworded");
        assert_ne!(prose,schema);
        assert!(schema_holds(&prose));
        let mut protocol=schema.clone();
        protocol["definitions"]["Protocol"]["const"]["grantFormat"]=Value::from(protocol["definitions"]["Protocol"]["const"]["grantFormat"].as_u64().unwrap()+1);
        assert!(!schema_holds(&protocol));
        let mut shape=schema.clone();
        shape["definitions"]["Grant"]["required"].as_array_mut().unwrap().pop();
        assert!(!schema_holds(&shape));
    }

    fn checkout(name:&str,edit:impl FnOnce(&mut Value,&mut Value))->std::path::PathBuf{
        let root=std::env::temp_dir().join(format!("semio-capacity-contract-{}-{name}",std::process::id()));
        let mut policy:Value=serde_json::from_str(POLICY_SOURCE).unwrap();
        let mut schema=host_capacity::SCHEMA.clone();
        edit(&mut policy,&mut schema);
        for (path,document) in [(POLICY_PATH,policy),(SCHEMA_PATH,schema)]{
            let file=root.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file,serde_json::to_vec_pretty(&document).unwrap()).unwrap();
        }
        root
    }

    #[test]
    fn a_checkout_with_edited_values_is_read_not_refused(){
        let root=checkout("values",|policy,schema|{
            let floor=&mut policy["hostCapacity"]["memory"]["floorMinimumMegabytes"];
            *floor=(floor.as_u64().unwrap()+1).into();
            schema["title"]="edited".into();
                    });
        let read=of(&root).expect("compatible checkout");
        assert_eq!(read["memory"]["floorMinimumMegabytes"].as_u64().unwrap(),EMBEDDED["memory"]["floorMinimumMegabytes"].as_u64().unwrap()+1);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_checkout_with_another_grant_format_or_a_broken_policy_is_refused(){
        let format=checkout("format",|_,schema|{let value=&mut schema["definitions"]["Protocol"]["const"]["grantFormat"];*value=(value.as_u64().unwrap()+1).into();});
        assert!(of(&format).is_none());
        let invalid=checkout("invalid",|policy,_|policy["hostCapacity"]["wait"]["pollMilliseconds"]=0.into());
        assert!(of(&invalid).is_none());
        let missing=checkout("missing",|policy,_|{policy["hostCapacity"].as_object_mut().unwrap().remove("memory");});
        assert!(of(&missing).is_none());
        assert!(of(&std::env::temp_dir().join("semio-capacity-contract-absent")).is_none());
        for root in [format,invalid,missing]{fs::remove_dir_all(root).unwrap();}
    }

    #[test]
    fn the_checkout_equal_to_the_build_returns_the_compiled_policy(){
        let root=checkout("equal",|_,_|{});
        assert!(Arc::ptr_eq(&of(&root).unwrap(),&*EMBEDDED));
        fs::remove_dir_all(root).unwrap();
    }

#[test]
fn only_readable_incompatible_contracts_are_definitive(){
    let changed=checkout("definitive",|_,schema|{let value=&mut schema["definitions"]["Protocol"]["const"]["grantFormat"];*value=(value.as_u64().unwrap()+1).into();});
    let good=checkout("definitive-good",|_,_|{});
    assert!(definitive_mismatch(&changed));
    assert!(!definitive_mismatch(&good));
    fs::remove_file(good.join(SCHEMA_PATH)).unwrap();
    assert!(!definitive_mismatch(&good));
    for root in [changed,good]{fs::remove_dir_all(root).unwrap();}
}

    #[test]
    fn additive_policy_knobs_never_drift_the_schema_but_behavioural_edits_do(){
        for row in cases()["schema"].as_array().unwrap(){
            let mut schema=(*host_capacity::SCHEMA).clone();
            *schema.pointer_mut(row["at"].as_str().unwrap().rsplit_once('/').unwrap().0).unwrap().as_object_mut().unwrap()
                .entry(row["at"].as_str().unwrap().rsplit_once('/').unwrap().1.to_owned()).or_insert(Value::Null)=row["value"].clone();
            if let Some(list)=row["required"].as_str(){
                let name=row["at"].as_str().unwrap().rsplit_once('/').unwrap().1;
                schema.pointer_mut(list).unwrap().as_array_mut().unwrap().push(name.into());
            }
            assert_eq!(schema_holds(&schema),row["holds"].as_bool().unwrap(),"{}",row["name"]);
        }
    }
