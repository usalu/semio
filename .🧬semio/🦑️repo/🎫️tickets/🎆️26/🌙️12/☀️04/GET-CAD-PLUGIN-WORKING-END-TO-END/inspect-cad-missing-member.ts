import{existsSync,readFileSync,statSync,readdirSync}from"node:fs";
import{dirname,join,resolve}from"node:path";
const root=process.cwd(),target="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️writer/📦️packages/🦀️rust/Cargo.toml";
const owner="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml",folder="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot";
const workspace=resolve(dirname(join(root,owner)),"../../../../../../../..");for(const f of["Cargo.toml","Cargo.lock"]){try{let s=readFileSync(join(workspace,f),"utf8"),i=s.indexOf("semio-s-artifact-stdio-xml-snapshot-writer");console.log(f,"position",i,"context",s.slice(Math.max(0,i-300),i+800));}catch(e){console.log(String(e));}}
