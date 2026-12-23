"""The reactor law reads the state with the query the host sends first."""
import os,sys; sys.path.insert(0,os.path.dirname(os.path.abspath(__file__))); from rt_edit import edit
F='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/📦️document-archive-commands/🧪️tests/🪪️documentless/🦀️.rs'
edit(F,'protocol::AppCommand::ReadState { seq: 35 }','protocol::AppCommand::ReadState { seq: 35, query: br#"{"part":"files"}"#.to_vec() }')
