"""An input the guest refuses to admit logs why: the retained message, the wire size and the turn grant. apply.py live | apply.py copy (the integrator runs copy)."""
import os,sys
ROOT='/Users/ueli/Documents/semio'; BASE=ROOT if sys.argv[1]=='live' else ROOT+'/.cache/native-mcp/src'
F='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🎭️exports/🦀️.rs'
p=os.path.join(BASE,F); s=open(p,encoding='utf8').read()
if 'actor input admission refused' not in s:
    start=s.index('pub unsafe fn admit_input_owned(')
    old='Ok(Err(error))|Err(error)=>semio_plugin_abi::operation_authority::owned_result::encode_refusal(error.kind)}'
    at=s.index(old,start); end=s.find('\npub ',start+10); assert end<0 or at<end, 'no refusal arm inside admit_input_owned'
    new='Ok(Err(error))|Err(error)=>{let grant=input.grant;semio_plugin_abi::pure::log("error",&format!("actor input admission refused: {:?}: {} (wire {length} bytes, fuel {}, turn grant items={} copy={} capacity={} release={} depth={})",error.kind,error.message,input.work.fuel,grant.maximum_items,grant.maximum_copy_bytes,grant.maximum_capacity_bytes,grant.maximum_release_bytes,grant.maximum_depth));semio_plugin_abi::operation_authority::owned_result::encode_refusal(error.kind)}}'
    s=s[:at]+new+s[at+len(old):]; open(p,'w',encoding='utf8').write(s); print('edited',F)
