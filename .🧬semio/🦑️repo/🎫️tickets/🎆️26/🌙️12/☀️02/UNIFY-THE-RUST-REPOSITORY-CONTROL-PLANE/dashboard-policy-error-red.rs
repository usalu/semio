use semio_framework_repo_dashboard_wire::ipc::{bind_build_tools,SessionCommand};
fn main() {
 let root=std::env::temp_dir().join(format!("semio-no-policy-red-{}",std::process::id()));
 let mut command=SessionCommand{cmd:"repo".into(),args:vec!["fleet".into(),"status".into()],..SessionCommand::default()};
 let error=bind_build_tools(&root,None,std::iter::once(&mut command)).unwrap_err();
 println!("kind={:?} message={}",error.kind(),error);
 assert!(error.to_string().contains("Cannot read workspace build policy"));
}
