def geometry_fixture(body, tests):
    import re
    body=body.replace("pub struct Rect {pub w:f32,pub h:f32}","pub struct Rect {pub x:f32,pub y:f32,pub w:f32,pub h:f32}")
    body=body.replace("pub rect:Rect,pub content:","pub rect:Rect,pub visible_rect:Rect,pub content:")
    body=body.replace("    geometry: [u32; 8],","    pub(crate) geometry: [u32; 8],")
    body=re.sub(r"(CanvasMountedSourceClaim\{[^{}]*layout_epoch:[^,}]+)(})",r"\1,geometry:[0;8]\2",body)
    body=re.sub(r"Rect\{w:","Rect{x:0.0,y:0.0,w:",body)
    tests=re.sub(r"Rect\{w:","Rect{x:0.0,y:0.0,w:",tests)
    tests=tests.replace("rect:Rect{x:0.0,y:0.0,w:120.0,h:120.0},content:","rect:Rect{x:0.0,y:0.0,w:120.0,h:120.0},visible_rect:Rect{x:0.0,y:0.0,w:120.0,h:120.0},content:")
    start=tests.index("#[test]\nfn mounted_producer_retires_stale_viewer_without_publishing()")
    opening=tests.index("{",start)
    depth=0
    for i in range(opening,len(tests)):
        depth += (tests[i]=="{")-(tests[i]=="}")
        if depth==0:
            original=tests[start:i+1]
            break
    for field in ("rect","visible_rect"):
        altered=original.replace("mounted_producer_retires_stale_viewer_without_publishing","mounted_producer_rejects_stale_"+field)
        altered=altered.replace("content_revision:slot.content_revision+1",field+":Rect{x:1.0,..slot."+field+"}")
        assert altered!=original and "content_revision:slot.content_revision+1" not in altered
        tests+="\n"+altered
    return body,tests

