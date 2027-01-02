import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/";
const pins:Record<string,string>={[root+"🦀️.rs"]:"3e78d85818fb9f378cb6f758d6d8d20211ad836e14820588e5a6c897d7442bc0",[root+"💾️save/🔁️peer.rs"]:"d99c43430ea213a97d32ea02a7c97b3f9bdadccc93f97191df042e37d775f1ee",[root+"💾️save/📥️driver.rs"]:"45c252802f2337e1dc715552eace3836d1dc9773539df6c50145daa929e4a7dd"};
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("anchor drift: "+a);return s.replace(a,b)};
export function build(){const m=new Map<string,{before:string,after:string}>();for(const [p,h] of Object.entries(pins)){const before=readFileSync(p,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("preimage drift: "+p);m.set(p,{before,after:before})}
 const edit=(p:string,f:(s:string)=>string)=>{const x=m.get(root+p)!;x.after=f(x.after)};
 edit("🦀️.rs",s=>one(s,"    fn app_frame_program_fault(fault: &[u8], report: &[u8]) -> ProgramFault {","    pub(super) fn app_frame_program_fault(fault: &[u8], report: &[u8]) -> ProgramFault {"));
 edit("💾️save/🔁️peer.rs",s=>one(s,`    async fn request(&mut self, command: AppCommand, sequence: u64) -> Result<AppFrame, String> {
        let outcome = exchange(self.client, self.instance, vec![command]).await.map_err(|error| error.to_string())?;
        driver::one_save_reply(outcome.frames, sequence, app_frame_error_message)
    }`,`    async fn request(&mut self, command: AppCommand, sequence: u64) -> Result<AppFrame, String> {
        self.request_typed(command, sequence).await.map_err(|error| error.to_string())
    }`));
 edit("💾️save/🔁️peer.rs",s=>one(s,"impl driver::NativeMediaPeer for SavePeer<\x27_> {",`impl SavePeer<\x27_> {
    async fn request_typed(&mut self, command: AppCommand, sequence: u64) -> Result<AppFrame, super::super::ProgramFault> {
        let outcome = exchange(self.client, self.instance, vec![command]).await?;
        driver::one_save_reply(outcome.frames, sequence, super::super::wasm_program_exchange::app_frame_program_fault)
    }
}

impl driver::NativeMediaPeer for SavePeer<\x27_> {`));
 edit("💾️save/📥️driver.rs",s=>one(s,"    #[derive(Default)]\n    struct Submission(Option<AppCommand>);",`    #[test]
    fn save_reply_preserves_energy_wire_and_historical_text() {
        use semio_framework_value::ToValue;
        let source = semio_framework::Fault::new(semio_framework::FaultOrigin::App, semio_framework::FaultCode::new("energy.export.central-air"), "energy.export.central-air").with_param("en", "EnergyPlus idf cannot preserve the central-air design. In Export model, choose JSON.").with_param("de", "EnergyPlus idf kann die zentrale Lüftungsauslegung nicht erhalten. Unter Modell exportieren JSON auswählen.").with_param("format", "idf");
        let bytes = semio_os_kernel::pack_rt::encode_wire_value(&source.to_value());
        let frame = AppFrame::Error { in_reply_to: Some(7), fault: bytes, report: Vec::new() };
        let fault = one_save_reply(vec![frame], 7, super::super::super::wasm_program_exchange::app_frame_program_fault).unwrap_err();
        assert_eq!(fault.fault, Some(source));
        let history: super::super::super::ProgramFault = "timeTravel.frozen".into();
        assert!(history.fault.is_none());
        assert_eq!(history.to_string(), "timeTravel.frozen");
    }

    #[derive(Default)]
    struct Submission(Option<AppCommand>);`));
 return m;}
if(import.meta.main)console.log(JSON.stringify([...build()].map(([path,x])=>({path,before:createHash("sha256").update(x.before).digest("hex"),after:createHash("sha256").update(x.after).digest("hex")})),null,2));
