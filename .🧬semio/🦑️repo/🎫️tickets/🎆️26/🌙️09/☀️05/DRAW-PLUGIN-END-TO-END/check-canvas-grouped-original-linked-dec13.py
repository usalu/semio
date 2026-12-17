"""🔬 Link the mounted Viewer fixture with the rebuilt original Job code."""
from pathlib import Path
import sys

ticket=Path(__file__).resolve().parent
candidate_args=sys.argv[1:]
names=[arg.split('=',1)[1] for arg in candidate_args if arg.startswith('--candidate=')]
assert len(names)==1 and names[0].replace('-','').isalnum()
runner=ticket/'check-canvas-job-receipt-crates-dec13.py'
full=runner.read_text()
boundary='\n    if linked:\n        rsp=scratch/"caller.rsp"'
assert full.count(boundary)==1
build=full.split(boundary,1)[0]+'''
    adapter=scratch/"job_adapter.rs"
    adapter.write_text("pub use semio_framework_job_context::*;\\npub use semio_framework_job_testing_caller::OriginalJobFixtureCaller;\\n")
    args=[*library_paths,"-L","dependency="+str(scratch)]
    for package in ("semio-framework-job-context","semio-framework-job-testing-caller"):
        library=built[package]
        for extension in (".rmeta",".rlib"):
            args+=["--extern",package.replace("-","_")+"="+str(library.with_suffix(extension))]
    rsp=scratch/"mounted_adapter.rsp"
    rsp.write_text("\\n".join(args)+"\\n")
    facade=scratch/"libsemio_framework_job.rmeta"
    subprocess.run(rust+["--edition=2021","--crate-type=rlib","--crate-name=semio_framework_job",
        "--emit=metadata,link","-C","metadata=canvasclockdec13","@"+str(rsp),str(adapter),"-o",str(facade)],env=env,check=True)
    mounted=ticket/"check-canvas-shell-layer-budget-dec13.py"
    exact=mounted.read_text()
    exact=exact.replace("check-canvas-mounted-producer-dec13.py","check-canvas-grouped-original-mounted-dec13.py")
    anchor="script=runner.read_text()"
    assert exact.count(anchor)==1
    exact=exact.replace(anchor,anchor+"\\nscript=replace_job_facade(script,facade)",1)
    sys.argv=[str(mounted),*candidate_args]
    exec(compile(exact,str(mounted),"exec"),{"__file__":str(mounted),"facade":facade,
         "replace_job_facade":replace_job_facade})
'''

def replace_job_facade(script,facade):
    anchor="ns=scope['ns']"
    assert script.count(anchor)==1
    return script.replace(anchor,anchor+f"\nfacade=Path({str(facade)!r})"+"""
selected_paths=ns['paths']
selected_paths=[value for idx,value in enumerate(selected_paths)
    if not value.startswith('semio_framework_job=')
    and not (value=='--extern' and idx+1<len(selected_paths) and selected_paths[idx+1].startswith('semio_framework_job='))]
selected_paths+=['-L','dependency='+str(facade.parent),
    '--extern','semio_framework_job='+str(facade),
    '--extern','semio_framework_job='+str(facade.with_suffix('.rlib'))]
ns['paths']=selected_paths
""",1)

sys.argv=[str(runner),names[0],"--link-caller"]
exec(compile(build,str(runner),"exec"),{"__file__":str(runner),
    "candidate_args":candidate_args,"replace_job_facade":replace_job_facade})
