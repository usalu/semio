# 🧩️ Maps the guest's typed refusals of a command onto gateway codes instead of INTERNAL, with their fixture test: python3 apply-guest-refusal-codes.py [tree root, default .]
import os,sys,json
root=sys.argv[1] if len(sys.argv)>1 else '.'
folder=os.path.join(root,'🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🔀️dispatch/🔌️channel-port')
path=os.path.join(folder,'🦀️.rs')
source=open(path).read()
if 'mutation.target-missing' in source: sys.exit(f'already applied: {path}')
anchor='        "capability.not-found" => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()),\n        MODEL_MISSING_FAULT_CODE'
assert source.count(anchor)==1, 'the fault table moved; apply by hand'
arms='''        "mutation.target-missing" => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code, "remedy": { "en": "Read the document and name an id it holds.", "de": "Das Dokument lesen und eine darin vorhandene Kennung angeben." } })),
        "app.command.invalid-args" | "app.command.invalid-payload" => GatewayError::new(GatewayErrorCode::InputInvalid, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
'''
source=source.replace(anchor,anchor.replace('        MODEL_MISSING_FAULT_CODE',arms+'        MODEL_MISSING_FAULT_CODE'))
source+='''
#[cfg(test)]
mod guest_refusal_code_tests {
    use super::*;

    #[test]
    fn typed_guest_refusals_are_not_internal() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("guest-refusal-cases.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let code = row["faultCode"].as_str().unwrap().to_string();
            let error = map_fault(&Fault { code, message: "refused".to_string() });
            assert_eq!(serde_json::to_value(&error.code).unwrap(), row["code"], "{}", row["faultCode"]);
        }
    }
}
'''
cases=[{'faultCode':'mutation.target-missing','code':'NOT_FOUND'},{'faultCode':'app.command.invalid-args','code':'INPUT_INVALID'},{'faultCode':'app.command.invalid-payload','code':'INPUT_INVALID'},{'faultCode':'capability.not-found','code':'NOT_FOUND'},{'faultCode':'unnamed.guest.fault','code':'INTERNAL'}]
open(os.path.join(folder,'guest-refusal-cases.json'),'w').write(json.dumps(cases,indent=2)+'\n')
open(path+'.next','w').write(source); os.replace(path+'.next',path)
print('applied',path)
