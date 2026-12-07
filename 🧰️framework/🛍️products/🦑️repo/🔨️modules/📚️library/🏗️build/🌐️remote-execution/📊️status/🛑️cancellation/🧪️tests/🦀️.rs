use super::*;
use crate::{loopback::address as loopback, MESSAGES};

fn words(row: &Value) -> Vec<String> { row.as_array().unwrap().iter().map(|value|value.as_str().unwrap().to_owned()).collect() }

#[test]
fn the_local_plan_matches_the_neutral_fixture() {
    let fixture=parse(include_str!("🔣️.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let args=words(&row["argv"]);
        match Request::parse(&[],&args) {
            Ok(request)=>{
                assert_eq!(Some(request.target.as_str()),row["target"].as_str());
                assert_eq!(request.language.as_deref(),row["language"].as_str());
                assert_eq!(request.join.as_deref(),row["join"].as_str());
            }
            Err(error)=>{
                let key=format!("error.{}",row["error"].as_str().unwrap());
                assert!(MESSAGES["messages"][key.as_str()]["en"].as_str().is_some(), "{error}");
                assert!(error.contains('\n'), "{error}");
            }
        }
    }
    for value in words(&fixture["eligible"]) { assert!(loopback(&value).is_some(),"{value}"); }
    for value in words(&fixture["retained"]) { assert!(loopback(&value).is_none(),"{value}"); }
}

#[test]
fn reports_a_validated_result_or_cancellation_without_partial_receipt() {
    let request=Request::parse(&[], &["all-stuck".into()]).unwrap();
    let result=response(&request,br#"{"cancelled":[{"id":"abcd1234","action":"0123abcd","stage":"QUEUED","worker":null,"elapsedSeconds":10}]}"#,"de",&||false);
    assert!(matches!(result, Ok(text) if text.contains("abcd1234")&&text.contains("all-stuck")));
    assert!(matches!(response(&request,br#"{"cancelled":[{"id":"bad"}]}"#,"en",&||false),Err(Failure::Refused(_))));
    assert!(matches!(response(&request,br#"{"cancelled":[]}"#,"en",&||true),Err(Failure::Cancelled)));
}

#[test]
fn signed_transport_frames_are_closed_and_rendered_in_both_languages() {
    let fixture=parse(include_str!("🔣️.json")).unwrap();
    let request=Request::parse(&[], &["abcd1234".into()]).unwrap();
    for row in fixture["bridge"].as_array().unwrap() {
        let wire=json::to_string(&row["input"]);
        for language in ["en","de"] {
            let got=bridge_response(&request,wire.as_bytes(),language,&||false);
            match row["expected"].as_str().unwrap() {
                "success"=>assert!(matches!(got, Ok(text) if text.contains(&super::text(language,"cancel.none",&[])) && text.contains("abcd1234"))),
                kind=>{
                    let expected=match kind {
                        "http"=>both("error.cancel", &[("status","403")]),
                        "no-endpoint"=>both("error.join", &[("variable",environment_name("scheduler"))]),
                        "transport"=>both("cancel.transport", &[]),
                        _=>both("cancel.invalid", &[]),
                    };
                    assert!(matches!(got,Err(Failure::Refused(text)) if text==expected), "{}",row["id"]);
                }
            }
        }
        assert!(matches!(bridge_response(&request,wire.as_bytes(),"en",&||true),Err(Failure::Cancelled)));
    }
}
