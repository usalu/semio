//! 🧪️ Inclusive room applicability and documented connection laws.
use super::*;

#[test]
fn shared_room_scope_scenarios(){
 let rows:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌡️minimum-scope.json")).unwrap();
 for row in rows.as_array().unwrap(){
  let room=row["room"].as_str().unwrap();let mode=row["mode"].as_str().unwrap();let heated=row["heatedRoom"].as_str().unwrap();let direct=row["direct"].as_f64();let connected=row["connected"].as_f64();let occupied=row["occupied"].as_str().unwrap();let section=row["section"].as_str().unwrap();
  let actual=room_scope(room,mode,heated,direct,connected,occupied,section);let expected=match row["expected"].as_str().unwrap(){"Info"=>CheckStatus::Info,"NotApplicable"=>CheckStatus::NotApplicable,_=>CheckStatus::UnverifiedBasis};
  assert_eq!(actual,expected,"{}",row["id"]);
 }
}

#[test]
fn persisted_connected_room_case_routes_to_three_neutral_scope_results(){
 use semio_s_plugin_norm_compliance::design_case::CaseCatalogue;
 let rows:serde_json::Value=serde_json::from_str(include_str!("../../../../../../🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🌡️minimum-cases.json")).unwrap();
 let entry=Din4108RoomScopeCases::entries().remove(0);let mut case=Din4108RoomScopeCases::new_document_case(&entry,"room-connected");
 for row in rows[0]["texts"].as_array().unwrap(){case.values.texts.insert(row["id"].as_str().unwrap().into(),row["value"].as_str().unwrap().into());}
 for row in rows[0]["numbers"].as_array().unwrap(){case.values.numbers.insert(row["id"].as_str().unwrap().into(),row["value"].as_f64().unwrap());}
 let actual=Din4108RoomScopeCases::evaluate(&entry,AnnexChoice::De,&case);assert_eq!(actual.iter().map(|result|result.status).collect::<Vec<_>>(),vec![CheckStatus::Info,CheckStatus::Info,CheckStatus::Info]);
}
